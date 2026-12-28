export interface Count { name: string, requests: number }

export interface Traffic {
  requests: number
  visitors: number
  errors: number
  bytes_received: number
  bytes_sent: number
  average_milliseconds: number
  series: number[]
  series_minutes: number
  series_start: number
  paths: Count[]
  countries: Count[]
  devices: Count[]
  statuses: Count[]
  recent: { id: number, at: number, method: string, path: string, status: number, milliseconds: number }[]
}
