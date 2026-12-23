# LocalRun dashboard

Nuxt 4 and Nuxt UI, rendered in the browser (`ssr: false`). The Nuxt server delivers the files and forwards `/api/*` to the
backend (`server/api/[...].ts`).

```bash
make dev         # from the root of the repository: API and dashboard with hot reload
pnpm typecheck
pnpm build
```

| What | Where |
|------|-------|
| Colours, fonts and the wire | `app/assets/css/main.css` |
| Tunnels: list, start, stop, edit | `app/composables/useTunnels.ts`, `app/components/Tunnel*.vue` |
| Machines and their live usage | `app/composables/useMachines.ts`, `app/components/MachineRow.vue` |
| Session and API calls | `app/composables/useSession.ts`, `app/composables/useApi.ts` |
| Text, in English and Spanish | `i18n/locales` |

The dashboard must work without internet access: fonts and icons are part of the build. An icon used inside a Nuxt UI component
has to be listed in `icon.clientBundle.icons` (`nuxt.config.ts`).
