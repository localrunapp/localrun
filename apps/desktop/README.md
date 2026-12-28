# LocalRun desktop

The app: lists what runs on this machine and publishes it with a switch. Closing the window leaves it in the menu bar, with the
tunnels open. Built with Tauri; the work happens in
[`localrun-core`](../../crates/localrun-core), which the [`localrun`](../../crates/localrun-cli) command also uses.

Prototype. Quitting the app closes the tunnels. What each provider needs:

| Provider | Protocols | Needs |
|---|---|---|
| Cloudflare | HTTP | `cloudflared` (`brew install cloudflared`) |
| ngrok | HTTP, TCP (asks for a card), TLS (paid) | An account |
| Pinggy | HTTP, TCP, TLS, UDP; 60 minutes for free | `ssh`, and `npm install -g pinggy` for UDP |

The traffic of the last 30 days stays in `traffic.db`, in the data folder of LocalRun.

```bash
pnpm install
pnpm dev     # run it
pnpm build   # installers in target/release/bundle
pnpm icon    # icons for every system, from icons/app.png
```

The interface is Nuxt and Nuxt UI, like the dashboard, generated as static files. It must work without internet access: an icon
used inside a Nuxt UI component has to be listed in `icon.clientBundle.icons` (`nuxt.config.ts`).
