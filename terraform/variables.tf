variable "ferriskey_url" {
  type        = string
  description = "URL publique de l'API FerrisKey."
  default     = "http://localhost:3333"
}

variable "admin_username" {
  type      = string
  sensitive = true
  default   = "admin"
}

variable "admin_password" {
  type      = string
  sensitive = true
  default   = "admin"
}

variable "realm" {
  type    = string
  default = "yew-demo"
}

variable "client_id" {
  type    = string
  default = "yew-spa"
}

variable "redirect_uri" {
  type    = string
  default = "http://localhost:8080/"
}

variable "username" {
  type    = string
  default = "alice"
}

variable "user_password" {
  type      = string
  sensitive = true
  ephemeral = true
  default   = "Alice-demo-2026!"
}

