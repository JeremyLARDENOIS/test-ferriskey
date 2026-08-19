.PHONY: setup up provision app logs down reset test

setup: up provision app

up:
	docker compose up -d db migrations ferriskey ferriskey-console

provision:
	cd terraform && terraform init && terraform apply -auto-approve

app:
	docker compose up -d --build yew

logs:
	docker compose logs -f ferriskey yew

down:
	docker compose down

reset:
	docker compose down -v

test:
	./scripts/smoke-test.sh
	cd app && cargo test
