<p align="center">
  <img src="docs/assets/icon-dark.png" alt="LocalRun" width="96">
</p>

# LocalRun

Give your localhost a public address. LocalRun is a self-hosted dashboard that publishes local apps through Cloudflare quick
tunnels or Pinggy, with an optional password on the link and no LocalRun account.

![The Tunnels page: your machine on the left, the public addresses on the right](apps/website/public/screenshots/tunnels-light.webp)

## Quick start (Docker)

```bash
git clone https://github.com/localrunapp/localrun.git
cd localrun
docker compose up -d
```

| URL | What |
|-----|------|
| http://localhost:3006 | Dashboard |
| http://localhost:8000/docs | REST API (OpenAPI) |

The first visit asks you to choose a password. The portal needs the Docker socket to start tunnel
containers; data and the generated JWT key live in the `localrun-data` volume.

Your own domain on Cloudflare and ngrok do not work yet: see [known issues](docs/known-issues.md) and the
[roadmap](apps/website/content/en/5.project/2.roadmap.md). The full documentation is in
[`apps/website/content`](apps/website/content/en), in English and Spanish.

## Development

Requirements: [uv](https://docs.astral.sh/uv/), [pnpm](https://pnpm.io/) 9, Node 22, Docker.

```bash
make dev    # backend on :8000 and frontend on :3006, with hot reload
make test   # backend tests
make lint   # backend lint
make build  # portal Docker image
```

`make help` lists every target. Each app also has its own README. To send a change, read
[CONTRIBUTING.md](CONTRIBUTING.md); to report a vulnerability, [SECURITY.md](SECURITY.md).

## Repository layout

| Path | What | Stack |
|------|------|-------|
| `apps/backend` | Portal API: tunnels, services, servers, DNS | FastAPI, SQLModel, SQLite |
| `apps/frontend` | Portal dashboard | Nuxt 4, Tailwind 4 |
| `apps/cli` | `localrun` agent installed on each server (monitoring, terminal, service scan) | Node, OCLIF |
| `apps/tunnel-agent` | Lightweight tunnel containers with metrics, one image per provider | Go |
| `apps/website` | Website and documentation | Nuxt, Docus |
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
