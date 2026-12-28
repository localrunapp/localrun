# LocalRun website

Landing page and documentation, in English and Spanish. Built with [Docus](https://docus.dev) and Nuxt.

```bash
pnpm install
pnpm dev      # http://localhost:3000
pnpm build    # static site in .output/public
pnpm preview  # serve the build
```

| What | Where |
|------|-------|
| Landing text | `utils/siteCopy.ts` |
| Landing layout | `components/content/LandingPage.vue` |
| Documentation | `content/en`, `content/es` (same file names in both) |
| Version and download links | `utils/links.ts` |
| Language redirect at `/` | `public/index.html` |

https://localrun.app runs on a server with Dokploy, which builds the `Dockerfile` of this folder from `main`. The image serves the
static files with nginx on port 80:

```bash
docker build -t localrun-website apps/website
```

`NUXT_SITE_URL` sets the public address (default `https://localrun.app`). The build is plain static files: any static host works, with
`.output/public` as the folder to publish.

Only list a feature as tested after checking it end to end, and update both languages in the same change.
