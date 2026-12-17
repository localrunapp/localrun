# LocalRun: monorepo, puesta en marcha, UI y MCP

Fecha: 2026-12-17 · Estado: aprobado

## Objetivo

Dejar LocalRun como un proyecto open source que cualquiera pueda clonar, levantar con un
comando y usar: un solo repositorio, el portal funcionando de punta a punta, una UI
consistente y un servidor MCP para que agentes (Claude u otros) gestionen túneles.

## Punto de partida

- Seis carpetas sueltas en `~/Sites/localrun`, cada una con su propio repo git:
  `localrun` (portal: FastAPI + Nuxt 4), `cli-agent` (Node/OCLIF, 69 commits),
  `tunnel-agent` (Go, 27 commits), `webpage` (Nuxt, 1 commit), `auth-relay` (1 commit),
  `postman` (vacío). Además `preline/` (plantillas Pro con licencia pagada) y `resources/`.
- El portal tiene 6 archivos modificados sin commit (driver de Cloudflare, métricas,
  tablas de servers/services).
- Versionado por error: `backend/storage/agent-tarballs/*.tar.gz` y
  `backend/storage/reset_token.json`.
- Sin tests (`backend/tests/` solo tiene `conftest.py`).
- Nombres de imagen inconsistentes: `ghcr.io/localrun-tech/portal` vs `ghcr.io/localrunapp/*`.

## Fase 1 — Monorepo

El repo `localrunapp/localrun` (portal) pasa a ser la raíz:

```
apps/backend        FastAPI (antes backend/)
apps/frontend       Nuxt 4 (antes frontend/)
apps/cli            agente Node/OCLIF (antes ../cli-agent)
apps/tunnel-agent   Go (antes ../tunnel-agent)
apps/website        landing (antes ../webpage)
docs/               specs, assets (íconos de ../resources)
docker/             supervisord, entrypoint, healthcheck (antes build/)
.github/workflows   CI único con jobs por app filtrados por ruta
Makefile            make dev | make test | make build
docker-compose.yml  levanta el portal completo
```

- `cli-agent`, `tunnel-agent` y `webpage` se importan con `git subtree add` para conservar
  su historial.
- Quedan fuera: `auth-relay`, `postman`, `preline` (licencia incompatible).
- Se eliminan del índice git los tarballs y `reset_token.json`, y se agregan a `.gitignore`.
  Los binarios del agente se publican en GitHub Releases.
- El backend migra de Pipenv a `uv` (`pyproject.toml` + `uv.lock`), Python 3.11.
- Todas las imágenes bajo `ghcr.io/localrunapp/`.
- Antes de mover nada, los 6 cambios pendientes se commitean tal cual.

## Fase 2 — Que funcione

- Levantar backend (`:8000`) y frontend (`:3006`) en local y con Docker.
- Flujo crítico que debe funcionar sin errores: login → setup → crear servicio →
  levantar túnel Quick de Cloudflare → ver URL pública → detenerlo.
- Corregir lo que falle en ese flujo; los demás errores se listan en un issue, no se
  persiguen en esta fase.
- Tests mínimos con pytest: auth (login, token inválido), servicios (CRUD) y túneles
  (start/stop con el cliente Docker mockeado).

## Fase 3 — UI con Nuxt UI

- Reemplazar componentes propios por Nuxt UI (MIT, compatible con Tailwind 4).
- Layout: sidebar con navegación, header, dark mode y command palette (⌘K).
- Vistas servers, services, domains, providers, logs y settings con tablas, formularios
  y modales de Nuxt UI.
- Cada vista con estados de carga, vacío y error.
- Sin cambios de API salvo los que exija la UI.

## Fase 4 — MCP en el backend

- Endpoint `/mcp` (Streamable HTTP) con el SDK oficial `mcp` de Python, montado en la
  app FastAPI existente.
- Las tools llaman a los mismos use cases que las rutas REST; no hay lógica duplicada.
- Auth: API token Bearer generado y revocable desde Settings (nueva tabla `api_tokens`,
  guarda solo el hash).
- Tools: `list_services`, `create_service`, `start_tunnel`, `stop_tunnel`,
  `list_servers`, `list_domains`, `create_dns_record`, `get_metrics`, `get_logs`.
  `stop_tunnel` y `create_dns_record` llevan `destructiveHint: true`; las de lectura,
  `readOnlyHint: true`.
- Errores de los use cases se devuelven como resultado de tool con `isError: true` y un
  mensaje legible, nunca como excepción del servidor.
- Tests: cada tool con el use case mockeado, y un test de auth del endpoint.
- README con el snippet para conectarlo desde Claude (`claude mcp add --transport http`).

## Fuera de alcance

- Nuevos providers de túnel o DNS.
- Multiusuario / roles.
- Cambios al protocolo entre portal y `cli`/`tunnel-agent`.

## Criterios de éxito

1. `git clone` + `make dev` levanta backend y frontend sin pasos manuales extra.
2. El flujo crítico de la fase 2 funciona en el navegador.
3. `make test` pasa en CI.
4. Claude conectado a `/mcp` puede listar servicios y levantar/detener un túnel.
5. No queda en git ningún binario, token ni base de datos.
