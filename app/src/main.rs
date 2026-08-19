mod oidc;

use gloo_storage::{SessionStorage, Storage};
use oidc::{Claims, OidcClient, Tokens};
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;

const ISSUER: &str = "http://localhost:3333/realms/yew-demo";
const CLIENT_ID: &str = "yew-spa";
const REDIRECT_URI: &str = "http://localhost:8080/";

#[function_component(App)]
fn app() -> Html {
    let tokens = use_state(|| SessionStorage::get::<Tokens>("tokens").ok());
    let error = use_state(|| None::<String>);
    let loading = use_state(|| true);

    {
        let tokens = tokens.clone();
        let error = error.clone();
        let loading = loading.clone();
        use_effect_with((), move |_| {
            spawn_local(async move {
                match OidcClient::new(ISSUER, CLIENT_ID, REDIRECT_URI)
                    .handle_callback()
                    .await
                {
                    Ok(Some(received)) => {
                        let _ = SessionStorage::set("tokens", &received);
                        tokens.set(Some(received));
                    }
                    Ok(None) => {}
                    Err(message) => error.set(Some(message)),
                }
                loading.set(false);
            });
            || ()
        });
    }

    let login = {
        let error = error.clone();
        Callback::from(move |_| {
            let error = error.clone();
            spawn_local(async move {
                if let Err(message) = OidcClient::new(ISSUER, CLIENT_ID, REDIRECT_URI)
                    .login()
                    .await
                {
                    error.set(Some(message));
                }
            });
        })
    };

    let logout = {
        let tokens = tokens.clone();
        Callback::from(move |_| {
            SessionStorage::delete("tokens");
            tokens.set(None);
        })
    };

    let claims = tokens
        .as_ref()
        .and_then(|current| current.id_token.as_deref())
        .and_then(Claims::from_jwt);

    html! {
        <main>
            <nav>
                <span class="brand"><i></i>{"FerrisKey × Yew"}</span>
                <span class="status">{"OIDC · Authorization Code + PKCE"}</span>
            </nav>

            <section class="hero">
                <div>
                    <p class="eyebrow">{"FRICTIONLESS IDENTITY"}</p>
                    <h1>{"A Rust session,"}<br/><em>{"from end to end."}</em></h1>
                    <p class="lede">
                        {"This POC connects a Yew SPA to a FerrisKey realm provisioned by Terraform. "}
                        {"No client secret lives in the browser."}
                    </p>

                    if *loading {
                        <button disabled=true>{"Checking session…"}</button>
                    } else if tokens.is_none() {
                        <button onclick={login}>{"Sign in with FerrisKey"}<span>{"→"}</span></button>
                        <p class="hint">{"Demo account: alice"}</p>
                    } else {
                        <button class="secondary" onclick={logout}>{"End local session"}</button>
                    }

                    if let Some(message) = error.as_ref() {
                        <p class="error">{message}</p>
                    }
                </div>

                <aside>
                    <div class="orb"></div>
                    if let Some(user) = claims {
                        <div class="profile">
                            <div class="avatar">{user.initials()}</div>
                            <p class="label">{"SESSION ACTIVE"}</p>
                            <h2>{user.display_name()}</h2>
                            <p>{user.email.unwrap_or_else(|| "Verified identity".into())}</p>
                            <dl>
                                <div><dt>{"Issuer"}</dt><dd>{"yew-demo"}</dd></div>
                                <div><dt>{"Subject"}</dt><dd>{user.sub}</dd></div>
                            </dl>
                        </div>
                    } else {
                        <div class="profile locked">
                            <div class="lock">{"⌁"}</div>
                            <p class="label">{"PROTECTED ACCESS"}</p>
                            <h2>{"Ready to sign in"}</h2>
                            <p>{"FerrisKey will verify your identity and bring you back here."}</p>
                        </div>
                    }
                </aside>
            </section>

            <footer>
                <span>{"FerrisKey v0.7.1"}</span>
                <span>{"Realm / yew-demo"}</span>
                <span>{"Client / yew-spa"}</span>
            </footer>
        </main>
    }
}

fn main() {
    yew::Renderer::<App>::new().render();
}
