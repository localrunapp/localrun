# LocalRun website

Landing page, pricing and documentation, in English and Spanish. Built with [Docus](https://docus.dev) and Nuxt.

```bash
pnpm install
pnpm dev      # http://localhost:3000
pnpm build    # static site in .output/public
pnpm preview  # serve the build
```

| What | Where |
|------|-------|
| Landing and pricing text | `utils/siteCopy.ts` |
| Landing and pricing layout | `components/content/LandingPage.vue`, `pages/[[lang]]/pricing.vue` |
| Documentation | `content/en`, `content/es` (same file names in both) |
| Language redirect at `/` | `public/index.html` |

`NUXT_SITE_URL` sets the public address (default `https://localrun.app`). The build is plain static files: any static host
works, with `.output/public` as the folder to publish.

Only list a feature as tested after checking it end to end, and update both languages in the same change.
