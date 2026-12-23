# Contributing

Bug reports, documentation fixes and code are all welcome. For a large change, open an issue first so we can agree on the
approach before you spend time on it.

## Set up

You need [uv](https://docs.astral.sh/uv/), [pnpm](https://pnpm.io/) 9, Node 22 and Docker.

```bash
make dev    # API on :8000 and dashboard on :3006, with hot reload
make test   # API tests
```

If those ports are taken: `make dev BACKEND_PORT=8010 FRONTEND_PORT=3016`. The website has its own
[README](apps/website/README.md).

## Send a change

1. Create a branch from `main`.
2. Keep it to one topic. If you fix a bug in the API, add a test that fails without the fix.
3. Run the checks that CI runs:

   ```bash
   make test
   cd apps/backend && uv run ruff check . --select E9,F63,F7,F82
   cd apps/frontend && pnpm build
   ```

4. Write the commit as `type(scope): summary`, for example `fix(tunnels): remove the container on timeout`.
5. Open a pull request that says what changes for the user and how you tested it.

Changes to a tunnel provider need a real test: start the tunnel, open its public address and stop it. Say so in the pull
request.

Write code, comments and commits in English. The documentation exists in English and Spanish; if you only write one of them,
say so and we will help with the other.

By contributing you agree that your work is published under the [MIT license](LICENSE).
