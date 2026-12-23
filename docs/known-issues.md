# Known issues

Found while making the critical flow work. None of them blocks setup → login → Cloudflare quick tunnel → stop.

## Security

- **Agents register without a credential.** `/ws/agent`, `/agent/handshake` and `/agent/servers/{id}/terminal` accept any
  client that reaches port 8000, so a fake agent can appear in the portal or replace a real one. It needs an enrolment
  token shared by the portal and `apps/cli`.
- **Metric ingestion is open.** `/api/metrics/ingest`, `/analytics/log`, `/analytics/batch` and the healthcheck reports accept
  anonymous data.
- **CORS allows every origin** (`main.py`).

## Tunnels

- **ngrok does not work yet.** The driver is created without the authtoken, so the dashboard does not offer it. The driver also remembers its tunnels only in memory, so stopping one may not remove
  its container.
- **Your own domain does not work yet.** The API saves the Cloudflare token as `token`, but the tunnel and DNS drivers read
  `api_token`; the CNAME record is not created when the service starts; and the ingress rules (`managed_rules`) live in
  memory, so they are lost when the backend restarts. Needs a test with a real account. State sync skips these services.
- **No password on your own domain.** Named tunnels use the official `cloudflared` image, without the LocalRun proxy that
  asks for it, so starting one with a password fails instead of publishing it unprotected.
- **Free Pinggy tunnels expire after 60 minutes** and come back with another URL that the portal does not notice.
  The dashboard only counts the minutes left.
- **Metrics need host port 8000.** Tunnel containers report to `host.docker.internal:8000`; publishing the backend on
  another port leaves the metrics empty.
- `TunnelAgentService` (`app/infrastructure`) duplicates the drivers and nothing uses it.

## Dashboard

- **Nothing warns you when no app answers on the port.** The tunnel opens and visitors get a 502.
- **`POST /api/v1/update/docker` does nothing useful:** it asks Watchtower to update containers that no longer exist. The
  dashboard does not use it.
- **Tunnel traffic has no screen.** The API stores it when `enable_analytics` is on.
- Some API error messages are only in Spanish.

## Repository

- About 200 ruff warnings beyond the rules that CI enforces.
- The CLI is still released from `localrunapp/cli-agent`.
