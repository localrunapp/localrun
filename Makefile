-include .env
export

IMAGE := ghcr.io/localrunapp/portal
VERSION ?= latest
BACKEND_PORT ?= 8000
FRONTEND_PORT ?= 3006

.PHONY: help
help: ## Show available targets
	@grep -hE '^[a-zA-Z_-]+:.*?## .*$$' Makefile | awk 'BEGIN {FS = ":.*?## "}; {printf "  \033[36m%-16s\033[0m %s\n", $$1, $$2}'

.PHONY: install
install: ## Install backend and frontend dependencies
	cd apps/backend && uv sync
	cd apps/frontend && pnpm install

.PHONY: dev
dev: install ## Run backend and frontend with hot reload (BACKEND_PORT=8000 FRONTEND_PORT=3006)
	@trap 'kill 0' INT TERM; \
	(cd apps/backend && APP_PORT=$(BACKEND_PORT) uv run python main.py) & \
	(cd apps/frontend && BACKEND_INTERNAL_URL=http://localhost:$(BACKEND_PORT) NUXT_PUBLIC_WS_BASE_URL=ws://localhost:$(BACKEND_PORT) pnpm dev --port $(FRONTEND_PORT)) & \
	wait

.PHONY: test
test: ## Run backend tests
	cd apps/backend && uv run pytest

.PHONY: lint
lint: ## Lint backend
	cd apps/backend && uv run ruff check .

.PHONY: build
build: ## Build the portal Docker image
	docker build -t $(IMAGE):$(VERSION) .

.PHONY: up
up: ## Run the portal with docker compose
	docker compose up -d --build

.PHONY: down
down: ## Stop the portal
	docker compose down
