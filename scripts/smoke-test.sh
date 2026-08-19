#!/usr/bin/env bash
set -euo pipefail

: "${FERRISKEY_URL:=http://localhost:3333}"
: "${REALM:=yew-demo}"
: "${CLIENT_ID:=yew-spa}"
: "${DEMO_USERNAME:=alice}"
: "${DEMO_PASSWORD:=Alice-demo-2026!}"

DISCOVERY=$(curl -fsS "${FERRISKEY_URL}/realms/${REALM}/.well-known/openid-configuration")
jq -e '.issuer and .authorization_endpoint and .token_endpoint and .jwks_uri' <<<"$DISCOVERY" >/dev/null

STATUS=$(curl -sS -o /tmp/ferriskey-poc-token.json -w '%{http_code}' \
  -X POST "${FERRISKEY_URL}/realms/${REALM}/protocol/openid-connect/token" \
  -H "Content-Type: application/x-www-form-urlencoded" \
  --data-urlencode "grant_type=password" \
  --data-urlencode "client_id=${CLIENT_ID}" \
  --data-urlencode "username=${DEMO_USERNAME}" \
  --data-urlencode "password=${DEMO_PASSWORD}")

# The SPA client intentionally disables the password grant.
[[ "$STATUS" == "400" || "$STATUS" == "401" ]]
echo "Smoke test OK: discovery is valid and the password grant is disabled (${STATUS})."
