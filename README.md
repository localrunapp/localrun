<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/assets/icon-white.png">
    <img src="docs/assets/icon-dark.png" alt="LocalRun" width="96">
  </picture>
</p>

# LocalRun

Give your localhost a public address. LocalRun is an app for Mac and Linux that lists what runs on your computer and publishes it
with a switch, through Cloudflare, ngrok or Pinggy. It has no account and no server of its own.

![The Apps page: your computer on the left, the public addresses on the right](apps/website/public/screenshots/apps-light.webp)

- Finds the apps that you start and the ones in Docker.
- Publishes HTTP, TCP, TLS and UDP, and says when a provider asks for a paid plan.
- Keeps an address in your own domain, with Cloudflare.
- Checks each public address from the internet, and opens lost tunnels again.
- Shows the traffic of each app, kept on your computer.
- Has an MCP server, so your AI agent can publish an app. It asks you first.

## Install

Download it from [Releases](https://github.com/localrunapp/localrun/releases): a `.dmg` for Mac, or a `.deb`, `.rpm` or AppImage for
Linux. For tunnels through Cloudflare, also install `cloudflared` (`brew install cloudflared`).

It is an early version, and Apple has not notarized it. The first time, macOS blocks it: go to **System Settings → Privacy &
Security** and select **Open Anyway**. The [installation page](apps/website/content/en/1.getting-started/2.installation.md) has
the details.

The app cannot ask for a password yet: anyone with the address can open what you publish.

The full documentation is in [`apps/website/content`](apps/website/content/en), in English and Spanish.

## Docker panel

The first version of LocalRun is a web panel that runs in Docker. It can put a password on the link and has an agent for other
machines.

```bash
git clone https://github.com/localrunapp/localrun.git
cd localrun
docker compose up -d
```

Open http://localhost:3006 and choose a password. The panel needs the Docker socket to start tunnel containers. Read its
[documentation](apps/website/content/en/3.docker/01.installation.md) and [known issues](docs/known-issues.md).

## Development

The app needs [Rust](https://rustup.rs/), [pnpm](https://pnpm.io/) 9, Node 22 and the
[requirements of Tauri](https://tauri.app/start/prerequisites/):

```bash
cd apps/desktop
pnpm install
pnpm dev                 # run the app
cargo test --workspace   # tests
```

The Docker panel needs [uv](https://docs.astral.sh/uv/), pnpm, Node and Docker:

```bash
make dev    # backend on :8000 and frontend on :3006, with hot reload
make test   # backend tests
```

Each app has its own README. To send a change, read [CONTRIBUTING.md](CONTRIBUTING.md); to report a vulnerability,
[SECURITY.md](SECURITY.md).

## Repository layout

| Path | What | Stack |
|------|------|-------|
| `apps/desktop` | The app: window and menu bar | Tauri, Nuxt |
| `crates/localrun-core` | Its engine: apps, tunnels, checks and traffic | Rust, SQLite |
| `crates/localrun-mcp` | MCP server of the app | Rust |
| `crates/localrun-cli` | The same engine from the terminal | Rust |
| `apps/website` | Website and documentation | Nuxt, Docus |
| `apps/backend`, `apps/frontend` | Docker panel | FastAPI, Nuxt |
| `apps/tunnel-agent` | Tunnel containers of the Docker panel | Go |
| `apps/cli` | Agent of the Docker panel for other machines | Node, OCLIF |
| `docs/` | Specs, plans and assets | |

## Releases

| Tag | Publishes |
|-----|-----------|
| `desktop-vX.Y.Z` | Installers of the app for Mac and Linux, on the GitHub release |
| `portal-vX.Y.Z` | `ghcr.io/localrunapp/portal` (amd64, arm64) |
| `cli-vX.Y.Z` | CLI tarballs for macOS, Linux and Windows on the GitHub release |
| `tunnel-agent-vX.Y.Z` | `ghcr.io/localrunapp/{cloudflared,ngrok,pinggy}` |

The website is a Docker image built from `main` ([apps/website](apps/website/README.md)).

## License

[MIT](LICENSE)
