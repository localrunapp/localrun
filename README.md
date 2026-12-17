<p align="center">
  <img src="docs/assets/icon-dark.png" alt="LocalRun" width="96">
</p>

# LocalRun

Self-hosted tunnel manager: expose local services through Cloudflare, ngrok or Pinggy and
manage their DNS from one dashboard.

## Quick start (Docker)

```bash
git clone https://github.com/localrunapp/localrun.git
cd localrun
JWT_SECRET_KEY=$(openssl rand -hex 32) docker compose up -d
```

| URL | What |
|-----|------|
| http://localhost:3006 | Dashboard |
| http://localhost:8000/docs | REST API (OpenAPI) |

The first visit opens the setup wizard. The portal needs the Docker socket to start tunnel
containers; data lives in the `localrun-data` volume.

## Development

Requirements: [uv](https://docs.astral.sh/uv/), [pnpm](https://pnpm.io/) 9, Node 22, Docker.

```bash
make dev    # backend on :8000 and frontend on :3006, with hot reload
make test   # backend tests
make lint   # backend lint
make build  # portal Docker image
```

`make help` lists every target. Each app also has its own README.

## Repository layout

| Path | What | Stack |
|------|------|-------|
| `apps/backend` | Portal API: tunnels, services, servers, DNS | FastAPI, SQLModel, SQLite |
| `apps/frontend` | Portal dashboard | Nuxt 4, Tailwind 4 |
| `apps/cli` | `localrun` agent installed on each server (monitoring, terminal, service scan) | Node, OCLIF |
| `apps/tunnel-agent` | Lightweight tunnel containers with metrics, one image per provider | Go |
| `apps/website` | Project website | Nuxt |
| `docker/` | Portal image runtime (supervisord, entrypoint, healthcheck) | |
| `docs/` | Specs, plans and assets | |

## Releases

Each app is released with its own tag:

| Tag | Publishes |
|-----|-----------|
| `portal-vX.Y.Z` | `ghcr.io/localrunapp/portal` (amd64, arm64) |
| `cli-vX.Y.Z` | CLI tarballs for macOS, Linux and Windows on the GitHub release |
| `tunnel-agent-vX.Y.Z` | `ghcr.io/localrunapp/{cloudflared,ngrok,pinggy}` |

## License

[MIT](LICENSE)
