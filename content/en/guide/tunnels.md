# Tunnels

LocalRun allows you to expose your local services to the internet using secure tunnels. We support multiple providers to give you flexibility and redundancy.

## Supported Providers

### Cloudflare
Cloudflare Tunnels (formerly Argo Tunnel) provide a secure way to connect your resources to Cloudflare without a publicly routable IP address.

- **Protocol**: HTTP, HTTPS, TCP, SSH, RDP
- **Authentication**: Cloudflare Access (optional)
- **Setup**: Requires a Cloudflare account and a configured domain.

### Ngrok
Ngrok is a popular tunneling service that provides public URLs for exposing your local web server.

- **Protocol**: HTTP, TCP, TLS
- **Features**: Request inspection, replay, and auth.
- **Setup**: Requires an Ngrok auth token.

## Creating a Tunnel

1. Navigate to the **Services** page.
2. Click on **Create Service**.
3. Select your desired **Provider** (Cloudflare or Ngrok).
4. Choose the **Protocol** (e.g., HTTP).
5. Enter the **Local Port** your service is running on.
6. (Optional) Configure a custom **Subdomain** or **Domain**.
7. Click **Create**.

Your tunnel will start automatically, and you will be provided with a public URL to access your service.
