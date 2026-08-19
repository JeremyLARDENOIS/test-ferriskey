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
}

data "ferriskey_openid_configuration" "demo" {
  realm = ferriskey_realm.demo.name
}

# The provider does not manage user credentials yet, so REST is retained only
# for this operation.
resource "terraform_data" "demo_user_password" {
  triggers_replace = {
    always_run = timestamp()
    user_id    = ferriskey_user.alice.user_uuid
  }

  provisioner "local-exec" {
    working_dir = path.module
    command     = "${path.module}/../scripts/set-user-password.sh"
    environment = {
      FERRISKEY_URL  = var.ferriskey_url
      ADMIN_USERNAME = var.admin_username
      ADMIN_PASSWORD = var.admin_password
      REALM          = ferriskey_realm.demo.name
      USER_ID        = ferriskey_user.alice.user_uuid
      DEMO_PASSWORD  = var.user_password
    }
  }
}
