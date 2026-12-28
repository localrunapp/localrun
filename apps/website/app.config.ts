export default defineAppConfig({
  ui: {
    colors: { primary: 'signal', neutral: 'zinc' },
  },
  seo: {
    titleTemplate: '%s · LocalRun',
    title: 'LocalRun',
    description: 'Give what runs on your computer a public address.',
  },
  header: { title: 'LocalRun' },
  github: {
    url: 'https://github.com/localrunapp/localrun',
    owner: 'localrunapp',
    name: 'localrun',
    branch: 'main',
    rootDir: 'apps/website',
  },
})
