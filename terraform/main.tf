resource "ferriskey_realm" "demo" {
  name = var.realm
}

resource "ferriskey_client" "yew_spa" {
  realm                        = ferriskey_realm.demo.name
  client_id                    = var.client_id
  name                         = "Yew OIDC demo"
  client_type                  = "public"
  public_client                = true
  enabled                      = true
  protocol                     = "openid-connect"
  service_account_enabled      = false
  direct_access_grants_enabled = false
  redirect_uris                = [var.redirect_uri]
}

resource "ferriskey_user" "alice" {
  realm          = ferriskey_realm.demo.name
  username       = var.username
  email          = "${var.username}@example.test"
  firstname      = "Alice"
  lastname       = "Demo"
  email_verified = true
  enabled        = true

  # Write-only: never stored in the plan or the state. Bump password_trigger
  # to send a new password to FerrisKey.
  password_wo        = var.user_password
  password_trigger   = "1"
  password_temporary = false
}

data "ferriskey_openid_configuration" "demo" {
  realm = ferriskey_realm.demo.name
}
