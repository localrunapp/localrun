# LocalRun desktop

The app: lists what runs on this machine and publishes it with a switch. Closing the window leaves it in the menu bar, with the
tunnels open. Built with Tauri; the work happens in
[`localrun-core`](../../crates/localrun-core), which the [`localrun`](../../crates/localrun-cli) command also uses.

Prototype. It needs `cloudflared` installed (`brew install cloudflared`), and quitting the app closes the tunnels.

```bash
pnpm install
pnpm dev     # run it
pnpm build   # installers in target/release/bundle
pnpm icon    # icons for every system, from icons/app.png
```

The interface is Nuxt and Nuxt UI, like the dashboard, generated as static files. It must work without internet access: an icon
used inside a Nuxt UI component has to be listed in `icon.clientBundle.icons` (`nuxt.config.ts`).
