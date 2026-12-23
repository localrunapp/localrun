export const REPO_URL = 'https://github.com/localrunapp/localrun'
export const WAITLIST_URL = `${REPO_URL}/issues/new?template=plus-waitlist.yml`
export const INSTALL_COMMANDS = [
  `git clone ${REPO_URL}.git`,
  'cd localrun',
  'docker compose up -d',
]
