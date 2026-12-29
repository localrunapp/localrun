LocalRun lists what runs on your computer and publishes it with a switch. It does not need Docker.
It is an early version, and it will still change.

**New in this version:** the app has a new icon, the white cube of the website. Nothing else changes.

## Download

| System | File |
|---|---|
| Mac, Apple or Intel chip, macOS 12 or later | `LocalRun_…_universal.dmg` |
| Debian 12, Ubuntu 22.04 or later | `LocalRun_…_amd64.deb` |
| Fedora | `LocalRun-….x86_64.rpm` |
| Other 64-bit Linux | `LocalRun_…_amd64.AppImage` |

**On a Mac,** macOS blocks it the first time, because it is not notarized by Apple yet. Open it once, then go to
**System Settings → Privacy & Security** and select **Open Anyway**.

Cloudflare tunnels need `cloudflared`: on a Mac, `brew install cloudflared`. On Linux, **Providers** shows the command.

## What it does

- Publishes HTTP, TCP, TLS and UDP with Cloudflare, ngrok or Pinggy, and says when a provider asks for a paid plan.
- Keeps an address in your own domain, with Cloudflare.
- Checks each public address from the internet, and opens lost tunnels again.
- Shows the traffic of each app, kept for 30 days on your computer.
- Lets AI agents publish an app through MCP. It always asks you first.

## Not tested yet

- ngrok and Pinggy Pro with a real account.
- Linux on a real desktop: the app was opened on a test system, and the packages were not installed on every distribution.

The app cannot ask visitors for a password yet: anyone with the address can open what you publish.
