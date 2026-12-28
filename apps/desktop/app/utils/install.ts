/** How to install cloudflared on this system. */
export function installCommand(platform = navigator.platform): string {
  if (platform.startsWith('Win')) return 'winget install --id Cloudflare.cloudflared'
  if (platform.startsWith('Mac')) return 'brew install cloudflared'
  const build = /aarch64|arm/.test(platform) ? 'arm64' : 'amd64'
  const url = `https://github.com/cloudflare/cloudflared/releases/latest/download/cloudflared-linux-${build}`
  return `mkdir -p ~/.local/bin && curl -fL ${url} -o ~/.local/bin/cloudflared && chmod +x ~/.local/bin/cloudflared`
}
