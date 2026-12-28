/** The engine answers in English. */
const KNOWN: [RegExp, string][] = [
  [/^cloudflared is not installed/, 'missing'],
  [/^The app does not answer/, 'app'],
  [/^The address does not exist/, 'name'],
  [/^The address does not answer/, 'tunnel'],
  [/^pinggy is not installed/, 'missingPinggy'],
  [/^(?<provider>\w+) took too long/, 'slow'],
  [/^Connect your ngrok account first/, 'noNgrok'],
  [/^That provider does not offer/, 'notOffered'],
  [/^That is not a valid token/, 'invalidToken'],
  [/^That is not an address of ngrok/, 'ngrokAddress'],
  [/ERR_NGROK_(105|106|107|4018)\b/, 'ngrokToken'],
  [/ERR_NGROK_8013\b/, 'ngrokCard'],
  [/ERR_NGROK_108\b/, 'ngrokSessions'],
  [/ERR_NGROK_(725|727|729)\b/, 'ngrokLimit'],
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
