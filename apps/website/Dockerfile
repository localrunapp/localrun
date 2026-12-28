# The website as static files behind nginx. Build it from the root of the repository:
#   docker build -t localrun-website apps/website
FROM node:22-bookworm-slim AS build
RUN corepack enable
WORKDIR /site
COPY package.json pnpm-lock.yaml .npmrc ./
RUN pnpm install --frozen-lockfile
COPY . .
RUN pnpm build

FROM nginx:1.29-alpine
COPY nginx.conf /etc/nginx/conf.d/default.conf
COPY --from=build /site/.output/public /usr/share/nginx/html
HEALTHCHECK CMD wget -qO /dev/null http://127.0.0.1/en || exit 1
