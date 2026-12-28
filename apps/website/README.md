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

Every change on `main` is published to GitHub Pages by `website-deploy.yml`. `NUXT_SITE_URL` sets the public address (default
`https://localrun.app`). The build is plain static files: any static host works, with `.output/public` as the folder to publish.

Only list a feature as tested after checking it end to end, and update both languages in the same change.

The `Dockerfile` builds the same files and serves them with nginx on port 80, for a server with Docker or Dokploy:
`docker build -t localrun-website apps/website`.
