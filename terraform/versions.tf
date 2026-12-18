terraform {
  required_version = ">= 1.11.0"

  required_providers {
    ferriskey = {
      source  = "ferriskey/ferriskey"
      version = "0.4.0"
    }
  }
}

provider "ferriskey" {
  url       = var.ferriskey_url
  realm     = "master"
  client_id = "admin-cli"
  username  = var.admin_username
  password  = var.admin_password
}
