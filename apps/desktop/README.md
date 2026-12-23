# LocalRun desktop

The menu bar app: lists the apps running on this machine and publishes them with a switch. Built with Tauri; the work happens in
[`localrun-core`](../../crates/localrun-core), which the [`localrun`](../../crates/localrun-cli) command also uses.

Prototype. It needs `cloudflared` installed (`brew install cloudflared`), and quitting the app closes the tunnels.

```bash
pnpm install
pnpm dev     # run it
pnpm build   # installers in target/release/bundle
pnpm icon    # icons for every system, from icons/app.png
```

The window is plain HTML in `ui/`, without a build step, until the dashboard moves here.
