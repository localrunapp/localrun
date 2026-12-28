/** The engine answers in English. */
const KNOWN: [RegExp, string][] = [
  [/^cloudflared is not installed/, 'missing'],
  [/^Cloudflare took too long/, 'slow'],
  [/^Cloudflare: there is no connection/, 'offline'],
  [/^No app answers on port (?<port>\d+)/, 'noApp'],
  [/^Port (?<port>\d+) is not available/, 'portBusy'],
  [/^That is not a Cloudflare token/, 'notToken'],
  [/^Cloudflare does not accept that token/, 'badToken'],
  [/^That token has no domains/, 'noDomains'],
  [/^That token needs the permission (?<permission>.+)/, 'permission'],
  [/^(?<host>\S+) is already in use in Cloudflare/, 'taken'],
  [/^(?<host>\S+) is already the address of port (?<port>\d+)/, 'repeated'],
  [/^(?<host>\S+) is public\. Close/, 'inUse'],
  [/^Use only letters, numbers and hyphens/, 'badName'],
]

export function useErrorText() {
  const { t } = useI18n()
  return (error: unknown): string => {
    const text = String(error)
    for (const [pattern, key] of KNOWN) {
      const match = pattern.exec(text)
      if (match) return t(`error.${key}`, { ...match.groups })
    }
    return text
  }
}
