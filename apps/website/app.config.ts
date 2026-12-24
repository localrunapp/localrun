export default defineAppConfig({
  ui: {
    colors: { primary: 'signal', neutral: 'zinc' },
  },
  seo: {
    titleTemplate: '%s · LocalRun',
    title: 'LocalRun',
    description: 'Self-hosted tunnel manager for what runs on your machine.',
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
