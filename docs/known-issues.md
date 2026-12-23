# Known issues

Found while making the critical flow work. None of them blocks setup → login → Cloudflare quick tunnel → stop.

## Security

- **Agents register without a credential.** `/ws/agent`, `/agent/handshake` and `/agent/servers/{id}/terminal` accept any
  client that reaches port 8000, so a fake agent can appear in the portal or replace a real one. It needs an enrolment
  token shared by the portal and `apps/cli`.
- **Metric ingestion is open.** `/api/metrics/ingest`, `/analytics/*` and the healthcheck reports accept anonymous data,
  and `DELETE /analytics/cleanup` needs no login.
- **CORS allows every origin** (`main.py`).

## Tunnels

- **ngrok does not work yet.** The dashboard saves the authtoken, but the driver is created without it, and the "new
  service" form does not offer ngrok. The driver also remembers its tunnels only in memory, so stopping one may not remove
  its container.
- **Your own domain does not work yet.** The dashboard saves the Cloudflare token as `token`, but the tunnel and DNS drivers
  read `api_token`; the CNAME record is not created when the service starts; and the ingress rules (`managed_rules`) live in
  memory, so they are lost when the backend restarts. Needs a test with a real account. State sync skips these services.
- **The Cloudflare token test sends the token in the URL** (`/providers/cloudflare/test?token=`), where logs can record it.
- **No password on your own domain.** Named tunnels use the official `cloudflared` image, without the LocalRun proxy that
  asks for it, so starting one with a password fails instead of publishing it unprotected.
- **Free Pinggy tunnels expire after 60 minutes** and come back with another URL that the portal does not notice.
- **Metrics need host port 8000.** Tunnel containers report to `host.docker.internal:8000`; publishing the backend on
  another port leaves the metrics empty.
- `TunnelAgentService` (`app/infrastructure`) duplicates the drivers and nothing uses it.

## Dashboard

- **The update button does nothing useful:** it asks Watchtower to update `localrun-backend` and `localrun-frontend`,
  containers that no longer exist. Update with Docker Compose.
- **The home page counters** showed 0 active services with two tunnels running.
- **Namecheap** has a driver but no settings page: its card leads to a 404.

- Vue reports hydration mismatches on `/services`.
- English and Spanish are mixed, the version in the header (`v1.0.0`) does not match the backend (`0.1.0`), and the
  services table overflows on narrow windows.
- Icons, lodash and ApexCharts load from a CDN, so the portal looks broken without internet access.

## Repository

- About 200 ruff warnings beyond the rules that CI enforces.
- `apps/frontend/README.md` mentions port 3001.
- The CLI is still released from `localrunapp/cli-agent`.
