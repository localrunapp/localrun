# Fase 1 — Monorepo: plan de implementación

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Convertir el repo del portal (`localrunapp/localrun`) en un monorepo con `apps/backend`, `apps/frontend`, `apps/cli`, `apps/tunnel-agent` y `apps/website`, sin perder historial ni romper el build de Docker.

**Architecture:** El repo del portal es la raíz. Sus carpetas `backend/` y `frontend/` se mueven con `git mv`; los otros tres repos entran con `git subtree add` desde sus carpetas locales (historial completo). Los workflows de cada app suben a `.github/workflows/` de la raíz con filtros de ruta y tags prefijados. El backend pasa de Pipenv a `uv`.

**Tech Stack:** git subtree, uv (Python 3.11), pnpm (Nuxt 4), npm (OCLIF), Go, Docker, GitHub Actions.

**Spec:** `docs/specs/2026-12-17-monorepo-ui-mcp-design.md` › Fase 1.

**Convenciones:** raíz = `/Users/guillermofarias/Sites/localrun/localrun`, rama `monorepo-restructure`. Todos los commits van con `git -c commit.gpgsign=false commit` y terminan con `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.

---

## Estructura final

```
apps/backend/        FastAPI   (git mv backend)
apps/frontend/       Nuxt 4    (git mv frontend)
apps/cli/            OCLIF     (subtree de ../cli-agent)
apps/tunnel-agent/   Go        (subtree de ../tunnel-agent)
apps/website/        Nuxt      (subtree de ../webpage)
docker/              supervisord.conf, entrypoint.sh, healthcheck.sh (git mv build)
scripts/             update.sh, test_ws.py, ws_check.py
docs/assets/         icon-white.png, icon-dark.png
.github/workflows/   portal-ci.yml, portal-image.yml, cli-release.yml,
                     tunnel-agent-ci.yml, tunnel-agent-image.yml
Dockerfile           portal (backend + frontend) con rutas apps/*
docker-compose.yml   portal
Makefile             dev | test | build | lint
README.md            visión general + quick start + tabla de apps
```

---

### Task 1: Guardar el trabajo pendiente y sacar lo que no debe estar en git

**Files:**
- Modify: `.gitignore`
- Untrack: `backend/storage/agent-tarballs/*`, `backend/storage/install-scripts/*`, `backend/storage/scripts/*`, `backend/storage/reset_token.json`

- [ ] **Step 1: Commitear los 6 cambios pendientes tal cual**

```bash
git add backend/app/integrations/cloudflare/tunnel_driver.py backend/routes/metrics.py backend/routes/router.py \
  frontend/app/components/Server/TableItem.vue frontend/app/pages/servers/index.vue frontend/app/pages/services/index.vue
git -c commit.gpgsign=false commit -m "wip: save pending tunnel driver, metrics and tables changes"
```

- [ ] **Step 2: Sacar del índice el storage versionado**

```bash
git rm -r --cached -q backend/storage
```

Los archivos quedan en disco; el backend los sigue leyendo en runtime desde `STORAGE_PATH`.

- [ ] **Step 3: Ignorar storage, bases de datos y lockfiles temporales**

Agregar al final de `.gitignore`:

```gitignore
# Runtime data
**/storage/
**/database/*.db
**/database/*.db-*
**/database/analytics.json
**/database/logs.json
**/database/stats/
```

- [ ] **Step 4: Verificar y commitear**

Run: `git status --short | grep -v '^D ' ; git ls-files | grep -cE 'storage/|\.db$'`
Expected: solo `.gitignore` modificado; el conteo es `0`.

```bash
git add .gitignore
git -c commit.gpgsign=false commit -m "chore: stop tracking runtime storage, binaries and tokens"
```

---

### Task 2: Mover el portal a `apps/` y `build/` a `docker/`

**Files:**
- Move: `backend/` → `apps/backend/`, `frontend/` → `apps/frontend/`, `build/` → `docker/`
- Move: `update.sh`, `test_ws.py`, `ws_check.py` → `scripts/`
- Delete: `Pipfile` (raíz, duplicado del backend), `.github/workflows/build-agent.yml` (apunta a `agent/macos`, que no existe)
- Modify: `Dockerfile`, `.dockerignore`

- [ ] **Step 1: Mover con historial**

```bash
mkdir -p apps scripts
git mv backend apps/backend
git mv frontend apps/frontend
git mv build docker
git mv update.sh test_ws.py ws_check.py scripts/
git rm -q Pipfile .github/workflows/build-agent.yml
```

- [ ] **Step 2: Actualizar rutas en `Dockerfile`**

Reemplazos exactos:

| Antes | Después |
|---|---|
| `COPY backend/Pipfile backend/Pipfile.lock ./` | (lo reemplaza la Task 3) |
| `COPY frontend/package.json frontend/pnpm-lock.yaml ./` | `COPY apps/frontend/package.json apps/frontend/pnpm-lock.yaml ./` |
| `COPY frontend/ ./` | `COPY apps/frontend/ ./` |
| `COPY backend/ ./backend/` | `COPY apps/backend/ ./backend/` |
| `COPY build/supervisord.conf ...` | `COPY docker/supervisord.conf ...` |
| `COPY build/entrypoint.sh ...` | `COPY docker/entrypoint.sh ...` |
| `COPY build/healthcheck.sh ...` | `COPY docker/healthcheck.sh ...` |

Dentro del contenedor las rutas (`/app/backend`, `/app/frontend`) no cambian, así que `docker/supervisord.conf` no se toca.

- [ ] **Step 3: Actualizar `.dockerignore`**

Reemplazar el bloque `# Frontend specific` y `# Backend specific` por:

```dockerignore
# Frontend specific
apps/frontend/.output/
apps/frontend/node_modules/
apps/frontend/.nuxt/
apps/frontend/.cache/

# Backend specific
apps/backend/storage/
apps/backend/database/*.db
apps/backend/database/*.db-*
apps/backend/.venv/

# Other apps (not part of the portal image)
apps/cli/
apps/tunnel-agent/
apps/website/
```

- [ ] **Step 4: Commit**

```bash
git add -A Dockerfile .dockerignore
git -c commit.gpgsign=false commit -m "refactor: move portal into apps/backend and apps/frontend"
```

---

### Task 3: Backend de Pipenv a uv

**Files:**
- Modify: `apps/backend/pyproject.toml`, `apps/backend/Makefile`, `Dockerfile` (stage `backend-builder` y runtime)
- Create: `apps/backend/uv.lock`, `apps/backend/.python-version`
- Delete: `apps/backend/Pipfile`, `apps/backend/Pipfile.lock`

- [ ] **Step 1: Dependencias completas en `pyproject.toml`**

Reemplazar `dependencies` y `[project.optional-dependencies]` por:

```toml
dependencies = [
    "fastapi>=0.109.0",
    "uvicorn[standard]>=0.27.0",
    "pydantic>=2.5.3",
    "pydantic-settings>=2.1.0",
    "httpx>=0.26.0",
    "sqlmodel>=0.0.14",
    "bcrypt>=4.1.0",
    "passlib>=1.7.4",
    "python-jose[cryptography]>=3.3.0",
    "requests>=2.31.0",
    "docker>=7.0.0",
    "psutil>=5.9.0",
    "tinydb>=4.8.0",
    "geoip2>=4.7.0",
    "user-agents>=2.2.0",
]

[dependency-groups]
dev = [
    "pytest>=7.4.0",
    "pytest-asyncio>=0.21.0",
    "pytest-cov>=4.1.0",
    "ruff>=0.1.0",
    "debugpy>=1.8.0",
]
```

Borrar las líneas `cache-dir = "/storage/cache/pycache/ruff"` y `cache_dir = "/storage/cache/pytest"` (rompen fuera del contenedor). Cambiar `source = ["backend/app"]` por `source = ["app"]`.

- [ ] **Step 2: Lock y versión de Python**

```bash
cd apps/backend
echo "3.11" > .python-version
rm -f uv.lock && uv lock && uv sync
git rm -q Pipfile Pipfile.lock
```

Expected: `uv sync` termina sin errores.

- [ ] **Step 3: Verificar que la app importa**

Run: `cd apps/backend && uv run python -c "import main; print('ok')"`
Expected: `ok` (puede imprimir logs del logger antes).

- [ ] **Step 4: `apps/backend/Makefile` con uv**

```makefile
.PHONY: install test lint format run clean

install:
	uv sync

test:
	uv run pytest

lint:
	uv run ruff check .

format:
	uv run ruff format .

run:
	uv run python main.py

clean:
	find . -type d -name __pycache__ -exec rm -rf {} +
```

- [ ] **Step 5: Stage `backend-builder` del `Dockerfile` con uv**

Reemplazar desde `# Install pipenv` hasta `RUN pipenv install --system --deploy` por:

```dockerfile
COPY --from=ghcr.io/astral-sh/uv:0.5 /uv /usr/local/bin/uv
COPY apps/backend/pyproject.toml apps/backend/uv.lock ./
RUN uv export --frozen --no-dev --no-hashes -o requirements.txt \
    && pip install --no-cache-dir -r requirements.txt
```

El runtime sigue copiando `site-packages` del builder, sin cambios.

- [ ] **Step 6: Build de la imagen**

Run: `docker build -t localrun-portal:dev .`
Expected: termina con `naming to docker.io/library/localrun-portal:dev`.

- [ ] **Step 7: Commit**

```bash
git add -A apps/backend Dockerfile
git -c commit.gpgsign=false commit -m "build(backend): migrate from pipenv to uv"
```

---

### Task 4: Importar cli, tunnel-agent y website con historial

**Files:**
- Create: `apps/cli/`, `apps/tunnel-agent/`, `apps/website/` (vía subtree)

- [ ] **Step 1: Confirmar que los repos origen no tienen cambios**

Run: `for r in cli-agent tunnel-agent webpage; do git -C ../$r status --porcelain | wc -l; done`
Expected: `0` tres veces.

- [ ] **Step 2: Subtree add**

```bash
git subtree add --prefix=apps/cli ../cli-agent main -m "chore: import cli-agent into apps/cli"
git subtree add --prefix=apps/tunnel-agent ../tunnel-agent main -m "chore: import tunnel-agent into apps/tunnel-agent"
git subtree add --prefix=apps/website ../webpage main -m "chore: import webpage into apps/website"
```

`git subtree` crea un merge commit; si git pide firma, anteponer `-c commit.gpgsign=false` (`git -c commit.gpgsign=false subtree add ...`).

- [ ] **Step 3: Verificar historial**

Run: `git log --oneline -- apps/cli | wc -l; git log --oneline -- apps/tunnel-agent | wc -l`
Expected: ≥ 69 y ≥ 27.

- [ ] **Step 4: Verificar que no entraron binarios**

Run: `git ls-files apps/cli apps/tunnel-agent apps/website | grep -E '\.(tar\.xz|tar\.gz|exe)$|/dist/|/tmp/' | head`
Expected: vacío. Si aparece algo, `git rm -r --cached` de esas rutas, sumarlas al `.gitignore` de la app y commitear `chore: untrack build artifacts`.

---

### Task 5: Workflows de GitHub en la raíz

**Files:**
- Move: `apps/cli/.github/workflows/release.yml` → `.github/workflows/cli-release.yml`
- Move: `apps/tunnel-agent/.github/workflows/ci.yml` → `.github/workflows/tunnel-agent-ci.yml`
- Move: `apps/tunnel-agent/.github/workflows/docker-publish.yml` → `.github/workflows/tunnel-agent-image.yml`
- Create: `.github/workflows/portal-ci.yml`, `.github/workflows/portal-image.yml`

GitHub solo lee `.github/` de la raíz. Cada app se publica con su propio tag prefijado: `portal-v*`, `cli-v*`, `tunnel-agent-v*`.

- [ ] **Step 1: Mover**

```bash
git mv apps/cli/.github/workflows/release.yml .github/workflows/cli-release.yml
git mv apps/tunnel-agent/.github/workflows/ci.yml .github/workflows/tunnel-agent-ci.yml
git mv apps/tunnel-agent/.github/workflows/docker-publish.yml .github/workflows/tunnel-agent-image.yml
```

- [ ] **Step 2: `cli-release.yml`**

- Trigger: `tags: ['cli-v*']`.
- Agregar bajo `jobs.build`: `defaults: { run: { working-directory: apps/cli } }`.
- En `actions/setup-node`: `cache-dependency-path: apps/cli/package-lock.json`.
- Donde el workflow lea la versión del tag (`github.ref_name` o `GITHUB_REF`), quitar el prefijo: `VERSION=${GITHUB_REF_NAME#cli-}`.
- Rutas de artefactos subidos al release: prefijar `apps/cli/` (p. ej. `apps/cli/dist/*.tar.xz`).

- [ ] **Step 3: `tunnel-agent-ci.yml`**

- Trigger: `push`/`pull_request` a `main` con `paths: ['apps/tunnel-agent/**', '.github/workflows/tunnel-agent-ci.yml']`.
- `defaults.run.working-directory: apps/tunnel-agent`; `cache-dependency-path` hacia `apps/tunnel-agent/`.

- [ ] **Step 4: `tunnel-agent-image.yml`**

- Trigger: `push: tags: ['tunnel-agent-v*']` + `workflow_dispatch`.
- `context: apps/tunnel-agent`, `file: apps/tunnel-agent/providers/${{ matrix.provider }}/Dockerfile`.
- Tags de `docker/metadata-action`:

```yaml
          tags: |
            type=match,pattern=tunnel-agent-v(\d+\.\d+\.\d+),group=1
            type=raw,value=latest
```

- [ ] **Step 5: Crear `portal-ci.yml`**

```yaml
name: Portal CI

on:
  pull_request:
    paths: ['apps/backend/**', 'apps/frontend/**', 'Dockerfile', '.github/workflows/portal-ci.yml']
  push:
    branches: [main]
    paths: ['apps/backend/**', 'apps/frontend/**', 'Dockerfile', '.github/workflows/portal-ci.yml']

jobs:
  backend:
    runs-on: ubuntu-latest
    defaults:
      run:
        working-directory: apps/backend
    steps:
      - uses: actions/checkout@v4
      - uses: astral-sh/setup-uv@v5
      - run: uv sync --frozen
      - run: uv run ruff check .
      - run: uv run pytest

  frontend:
    runs-on: ubuntu-latest
    defaults:
      run:
        working-directory: apps/frontend
    steps:
      - uses: actions/checkout@v4
      - uses: pnpm/action-setup@v4
        with:
          version: 9
      - uses: actions/setup-node@v4
        with:
          node-version: '22'
          cache: pnpm
          cache-dependency-path: apps/frontend/pnpm-lock.yaml
      - run: pnpm install --frozen-lockfile
      - run: pnpm run build

  image:
    runs-on: ubuntu-latest
    needs: [backend, frontend]
    steps:
      - uses: actions/checkout@v4
      - uses: docker/setup-buildx-action@v3
      - uses: docker/build-push-action@v5
        with:
          context: .
          push: false
          cache-from: type=gha
          cache-to: type=gha,mode=max
```

- [ ] **Step 6: Crear `portal-image.yml`**

```yaml
name: Portal image

on:
  push:
    tags: ['portal-v*']
  workflow_dispatch:

permissions:
  contents: read
  packages: write

jobs:
  publish:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: docker/setup-qemu-action@v3
      - uses: docker/setup-buildx-action@v3
      - uses: docker/login-action@v3
        with:
          registry: ghcr.io
          username: ${{ github.actor }}
          password: ${{ secrets.GITHUB_TOKEN }}
      - id: meta
        uses: docker/metadata-action@v5
        with:
          images: ghcr.io/localrunapp/portal
          tags: |
            type=match,pattern=portal-v(\d+\.\d+\.\d+),group=1
            type=raw,value=latest
      - uses: docker/build-push-action@v5
        with:
          context: .
          platforms: linux/amd64,linux/arm64
          push: true
          tags: ${{ steps.meta.outputs.tags }}
          labels: ${{ steps.meta.outputs.labels }}
          cache-from: type=gha
          cache-to: type=gha,mode=max
```

- [ ] **Step 7: Validar YAML y commitear**

Run: `for f in .github/workflows/*.yml; do python3 -c "import yaml,sys; yaml.safe_load(open('$f'))" && echo "ok $f"; done`
Expected: `ok` por cada archivo.

```bash
git add -A .github apps/cli/.github apps/tunnel-agent/.github
git -c commit.gpgsign=false commit -m "ci: move app workflows to the monorepo root with path filters and prefixed tags"
```

---

### Task 6: Makefile, docker-compose y nombres de imagen

**Files:**
- Modify: `Makefile` (raíz)
- Create: `docker-compose.yml`
- Move: `../resources/icon-white.png`, `../resources/icon-dark.png` → `docs/assets/`

- [ ] **Step 1: `Makefile` de la raíz**

```makefile
-include .env
export

IMAGE := ghcr.io/localrunapp/portal
VERSION ?= latest

.PHONY: help
help: ## Show available targets
	@grep -E '^[a-zA-Z_-]+:.*?## .*$$' $(MAKEFILE_LIST) | awk 'BEGIN {FS = ":.*?## "}; {printf "  \033[36m%-16s\033[0m %s\n", $$1, $$2}'

.PHONY: install
install: ## Install backend and frontend dependencies
	cd apps/backend && uv sync
	cd apps/frontend && pnpm install

.PHONY: dev
dev: install ## Run backend (:8000) and frontend (:3006) with hot reload
	@trap 'kill 0' INT TERM; \
	(cd apps/backend && uv run python main.py) & \
	(cd apps/frontend && pnpm dev --port 3006) & \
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
```

- [ ] **Step 2: `docker-compose.yml`**

```yaml
services:
  portal:
    build: .
    image: ghcr.io/localrunapp/portal:latest
    ports:
      - "8000:8000"
      - "3006:3006"
    volumes:
      - /var/run/docker.sock:/var/run/docker.sock
      - localrun-data:/data/localrun
    environment:
      JWT_SECRET_KEY: ${JWT_SECRET_KEY:-change-me}
    restart: unless-stopped

volumes:
  localrun-data:
```

- [ ] **Step 3: Íconos**

```bash
mkdir -p docs/assets
cp ../resources/icon-white.png ../resources/icon-dark.png docs/assets/
```

- [ ] **Step 4: Reemplazar `localrun-tech` por `localrunapp`**

Run: `grep -rln "localrun-tech" --exclude-dir=node_modules --exclude-dir=.git . | xargs sed -i '' 's/localrun-tech/localrunapp/g'; grep -rn "localrun-tech" --exclude-dir=node_modules --exclude-dir=.git . | wc -l`
Expected: `0`.

- [ ] **Step 5: Verificar `make help` y commitear**

Run: `make help`
Expected: lista `install dev test lint build up down`.

```bash
git add -A Makefile docker-compose.yml docs/assets
git -c commit.gpgsign=false commit -m "build: root Makefile, docker compose and localrunapp image names"
```

---

### Task 7: README de la raíz

**Files:**
- Modify: `README.md`

- [ ] **Step 1: Reescribir `README.md`** con estas secciones, en inglés (proyecto open source):

1. Título, una línea: *Self-hosted tunnel manager: expose local services through Cloudflare, ngrok or Pinggy and manage DNS from one dashboard.*
2. **Quick start (Docker)**: `docker compose up -d` y URLs `http://localhost:3006` (UI) y `http://localhost:8000/docs` (API).
3. **Development**: requisitos (uv, pnpm, Node 22, Docker), `make dev`, `make test`.
4. **Repository layout**: tabla `apps/backend`, `apps/frontend`, `apps/cli`, `apps/tunnel-agent`, `apps/website` con una línea cada una.
5. **Releases**: tags `portal-vX.Y.Z`, `cli-vX.Y.Z`, `tunnel-agent-vX.Y.Z` y qué publica cada uno.
6. **License**: MIT (archivo `LICENSE`).

Se elimina la sección de cómo crear un token de GitHub para publicar (lo hace CI).

- [ ] **Step 2: Commit**

```bash
git add README.md
git -c commit.gpgsign=false commit -m "docs: monorepo README"
```

---

### Task 8: Verificación de la fase

- [ ] **Step 1:** `make install` termina sin errores.
- [ ] **Step 2:** `make dev` levanta: `curl -s localhost:8000/docs -o /dev/null -w '%{http_code}'` → `200`, y `curl -s localhost:3006 -o /dev/null -w '%{http_code}'` → `200`. Si alguno falla, anotar el error: es el punto de partida de la fase 2, no se arregla aquí.
- [ ] **Step 3:** `docker build -t localrun-portal:dev .` termina sin errores.
- [ ] **Step 4:** `git ls-files | grep -E '\.(db|tar\.gz|tar\.xz)$|reset_token'` → vacío.
- [ ] **Step 5:** `git log --oneline main..monorepo-restructure` muestra los commits de las tasks 1–7.

No se hace push ni se archivan los repos `cli-agent`, `tunnel-agent` y `webpage` en GitHub: eso lo decide el dueño al revisar la rama.
