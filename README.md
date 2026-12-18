# Rust OIDC POC: FerrisKey + Terraform + Yew

This repository starts a local FerrisKey instance, provisions a realm, a public
OIDC client, and a user with Terraform, then serves a Yew SPA that uses the
Authorization Code flow with PKCE.

## Getting started

Prerequisites: Docker Compose, Terraform, `curl`, `jq`, and `make`.

```bash
cp .env.example .env
make setup
```

Then open:

- Yew application: http://localhost:8080
- FerrisKey console: http://localhost:5555
- FerrisKey API: http://localhost:3333

Demo credentials: `alice` / `Alice-demo-2026!`.
Administration console: `admin` / `admin`.

## What Terraform creates

- the `yew-demo` realm;
- the public `yew-spa` client, with no secret or password grant;
- the exact redirect URI `http://localhost:8080/`;
- the `alice` user with a non-temporary password.

The [`ferriskey/ferriskey`](https://github.com/ferriskey/terraform-provider-ferriskey)
provider declaratively manages the realm, client, redirect URIs, and user,
including the user's password. The password is passed through the write-only
`password_wo` attribute from an ephemeral variable, so it is never stored in
the plan or the state (Terraform >= 1.11). Because Terraform cannot compare a
value it does not keep, the password is only sent on creation and when
`password_trigger` changes: bump it whenever you change the password.

## Flow security

The SPA generates `state`, `nonce`, and an S256 PKCE pair. It validates `state`
before exchanging the code. Tokens are stored in `sessionStorage`, so they are
deleted when the tab is closed. ID token claims are read locally only for
display purposes: an API must always validate the signature, issuer, audience,
expiration, and nonce on the server.

## Commands

```bash
make test       # OIDC discovery + Rust tests
make logs       # FerrisKey/Yew logs
make down       # stop the services
make reset      # also delete the local database
```

The FerrisKey API and migration images are pinned to the same version (`0.7.1`)
to keep the schema and binary consistent.
