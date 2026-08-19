use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use gloo_net::http::Request;
use gloo_storage::{SessionStorage, Storage};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use url::Url;

#[derive(Clone)]
pub struct OidcClient {
    issuer: &'static str,
    client_id: &'static str,
    redirect_uri: &'static str,
}

#[derive(Debug, Deserialize)]
struct Discovery {
    authorization_endpoint: String,
    token_endpoint: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct Tokens {
    pub access_token: String,
    pub id_token: Option<String>,
    pub refresh_token: Option<String>,
    pub expires_in: Option<u64>,
}

#[derive(Debug, Deserialize)]
pub struct Claims {
    pub sub: String,
    pub preferred_username: Option<String>,
    pub name: Option<String>,
    pub email: Option<String>,
    pub nonce: Option<String>,
}

impl Claims {
    pub fn from_jwt(jwt: &str) -> Option<Self> {
        let payload = jwt.split('.').nth(1)?;
        let decoded = URL_SAFE_NO_PAD.decode(payload).ok()?;
        serde_json::from_slice(&decoded).ok()
    }

    pub fn display_name(&self) -> String {
        self.name
            .clone()
            .or_else(|| self.preferred_username.clone())
            .unwrap_or_else(|| "User".into())
    }

    pub fn initials(&self) -> String {
        self.display_name()
            .split_whitespace()
            .filter_map(|part| part.chars().next())
            .take(2)
            .collect::<String>()
            .to_uppercase()
    }
}

impl OidcClient {
    pub const fn new(
        issuer: &'static str,
        client_id: &'static str,
        redirect_uri: &'static str,
    ) -> Self {
        Self {
            issuer,
            client_id,
            redirect_uri,
        }
    }

    async fn discovery(&self) -> Result<Discovery, String> {
        Request::get(&format!("{}/.well-known/openid-configuration", self.issuer))
            .send()
            .await
            .map_err(|error| format!("OIDC discovery is unavailable: {error}"))?
            .json()
            .await
            .map_err(|error| format!("Invalid discovery response: {error}"))
    }

    pub async fn login(&self) -> Result<(), String> {
        let discovery = self.discovery().await?;
        let verifier = random_urlsafe(48)?;
        let state = random_urlsafe(24)?;
        let nonce = random_urlsafe(24)?;
        let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()));

        SessionStorage::set("pkce_verifier", verifier).map_err(|e| e.to_string())?;
        SessionStorage::set("oidc_state", &state).map_err(|e| e.to_string())?;
        SessionStorage::set("oidc_nonce", &nonce).map_err(|e| e.to_string())?;

        let mut authorization =
            Url::parse(&discovery.authorization_endpoint).map_err(|error| error.to_string())?;
        authorization
            .query_pairs_mut()
            .append_pair("response_type", "code")
            .append_pair("client_id", self.client_id)
            .append_pair("redirect_uri", self.redirect_uri)
            .append_pair("scope", "openid profile email")
            .append_pair("state", &state)
            .append_pair("nonce", &nonce)
            .append_pair("code_challenge", &challenge)
            .append_pair("code_challenge_method", "S256");

        web_sys::window()
            .ok_or("Browser window unavailable")?
            .location()
            .assign(authorization.as_str())
            .map_err(|error| format!("{error:?}"))
    }

    pub async fn handle_callback(&self) -> Result<Option<Tokens>, String> {
        let window = web_sys::window().ok_or("Browser window unavailable")?;
        let href = window.location().href().map_err(|e| format!("{e:?}"))?;
        let current = Url::parse(&href).map_err(|error| error.to_string())?;
        let params = current
            .query_pairs()
            .collect::<std::collections::HashMap<_, _>>();

        if let Some(message) = params.get("error") {
            return Err(format!("FerrisKey rejected the sign-in request: {message}"));
        }
        let Some(code) = params.get("code") else {
            return Ok(None);
        };
        let returned_state = params.get("state").ok_or("Missing state parameter")?;
        let expected_state: String =
            SessionStorage::get("oidc_state").map_err(|_| "OIDC session expired")?;
        if returned_state.as_ref() != expected_state {
            return Err("OIDC state validation failed".into());
        }
        let verifier: String =
            SessionStorage::get("pkce_verifier").map_err(|_| "Missing PKCE verifier")?;
        let discovery = self.discovery().await?;
        let body = url::form_urlencoded::Serializer::new(String::new())
            .append_pair("grant_type", "authorization_code")
            .append_pair("client_id", self.client_id)
            .append_pair("redirect_uri", self.redirect_uri)
            .append_pair("code", code)
            .append_pair("code_verifier", &verifier)
            .finish();

        let response = Request::post(&discovery.token_endpoint)
            .header("Content-Type", "application/x-www-form-urlencoded")
            .body(body)
            .map_err(|error| error.to_string())?
            .send()
            .await
            .map_err(|error| format!("Could not exchange authorization code: {error}"))?;
        if !response.ok() {
            return Err(format!("Authorization code exchange rejected ({})", response.status()));
        }
        let tokens = response.json::<Tokens>().await.map_err(|e| e.to_string())?;
        let expected_nonce: String =
            SessionStorage::get("oidc_nonce").map_err(|_| "Missing OIDC nonce")?;
        let claims = tokens
            .id_token
            .as_deref()
            .and_then(Claims::from_jwt)
            .ok_or("Missing or unreadable ID token")?;
        if claims.nonce.as_deref() != Some(expected_nonce.as_str()) {
            return Err("OIDC nonce validation failed".into());
        }
        SessionStorage::delete("pkce_verifier");
        SessionStorage::delete("oidc_state");
        SessionStorage::delete("oidc_nonce");
        window
            .history()
            .map_err(|e| format!("{e:?}"))?
            .replace_state_with_url(&wasm_bindgen::JsValue::NULL, "", Some("/"))
            .map_err(|e| format!("{e:?}"))?;
        Ok(Some(tokens))
    }
}

fn random_urlsafe(bytes: usize) -> Result<String, String> {
    let mut value = vec![0_u8; bytes];
    getrandom::fill(&mut value).map_err(|error| error.to_string())?;
    Ok(URL_SAFE_NO_PAD.encode(value))
}

#[cfg(test)]
mod tests {
    use super::Claims;

    #[test]
    fn uses_username_as_display_name() {
        let claims = Claims {
            sub: "123".into(),
            preferred_username: Some("alice".into()),
            name: None,
            email: None,
            nonce: None,
        };
        assert_eq!(claims.display_name(), "alice");
        assert_eq!(claims.initials(), "A");
    }
}
