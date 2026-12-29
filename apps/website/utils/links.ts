export const REPO_URL = 'https://github.com/localrunapp/localrun'

/** The version of the app that the site offers. Change it after publishing a new one. */
const APP_VERSION = '0.4.0-alpha.2'
export const RELEASE_URL = `${REPO_URL}/releases/tag/desktop-v${APP_VERSION}`
const FILES_URL = `${REPO_URL}/releases/download/desktop-v${APP_VERSION}`

export const DOWNLOADS = [
  { system: 'Mac', icon: 'i-simple-icons-apple', url: `${FILES_URL}/LocalRun_${APP_VERSION}_universal.dmg` },
  { system: 'Linux', icon: 'i-simple-icons-linux', url: `${FILES_URL}/LocalRun_${APP_VERSION}_amd64.deb` },
]
