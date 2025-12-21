# DNS Management

LocalRun simplifies DNS management by integrating directly with your DNS providers. This allows for automatic record creation when you expose services.

## Supported Providers

### Cloudflare
If you manage your domain on Cloudflare, LocalRun can automatically create `CNAME` records pointing to your tunnels.

### Namecheap
Support for Namecheap allows you to manage records for domains registered there.

## Configuration

To configure a DNS provider:
1. Go to **Settings** > **DNS Providers**.
2. Select your provider.
3. Enter your **API Key** and **Secret**.
4. Click **Save**.

## Automatic Records

When creating a service, you can enable **Auto DNS**. This will:
1. Create a `CNAME` record for your chosen subdomain pointing to the tunnel URL.
2. Ensure the record is proxied (for Cloudflare) if desired.
3. Clean up the record when the service is deleted.
