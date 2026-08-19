output "issuer" {
  value = data.ferriskey_openid_configuration.demo.issuer
}

output "application" {
  value = var.redirect_uri
}

output "demo_username" {
  value = ferriskey_user.alice.username
}

output "client_uuid" {
  value = ferriskey_client.yew_spa.client_uuid
}
