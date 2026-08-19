#!/usr/bin/env bash
set -euo pipefail

: "${FERRISKEY_URL:?FERRISKEY_URL is required}"
: "${ADMIN_USERNAME:?ADMIN_USERNAME is required}"
: "${ADMIN_PASSWORD:?ADMIN_PASSWORD is required}"
: "${REALM:?REALM is required}"
: "${USER_ID:?USER_ID is required}"
: "${DEMO_PASSWORD:?DEMO_PASSWORD is required}"

for binary in curl jq; do
  command -v "$binary" >/dev/null || {
    echo "Error: '$binary' is required." >&2
    exit 1
  }
done

token_response=$(curl --fail-with-body --silent --show-error \
  -X POST "${FERRISKEY_URL}/realms/master/protocol/openid-connect/token" \
  -H "Content-Type: application/x-www-form-urlencoded" \
  --data-urlencode "grant_type=password" \
  --data-urlencode "client_id=admin-cli" \
  --data-urlencode "username=${ADMIN_USERNAME}" \
  --data-urlencode "password=${ADMIN_PASSWORD}")
token=$(jq -er '.access_token' <<<"${token_response}")

payload=$(jq -nc --arg password "$DEMO_PASSWORD" \
  '{credential_type:"password",temporary:false,value:$password}')

curl --fail-with-body --silent --show-error \
  -X PUT "${FERRISKEY_URL}/realms/${REALM}/users/${USER_ID}/reset-password" \
  -H "Authorization: Bearer ${token}" \
  -H "Content-Type: application/json" \
  --data "$payload" >/dev/null

echo "Demo user password configured."
