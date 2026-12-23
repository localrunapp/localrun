const { invoke } = window.__TAURI__.core

const REFRESH_EVERY = 3000
const COPIED_FOR = 1500

const text = {
  en: {
    quit: 'Quit',
    empty: 'No apps running. Start one and it will show up here.',
    publish: name => `Publish ${name}`,
    opening: 'Opening…',
    stopped: 'stopped',
    copy: 'Copy',
    copied: 'Copied',
    failed: 'Could not publish it.',
  },
  es: {
    quit: 'Salir',
    empty: 'No hay apps corriendo. Inicia una y aparecerá aquí.',
    publish: name => `Publicar ${name}`,
    opening: 'Abriendo…',
    stopped: 'detenida',
    copy: 'Copiar',
    copied: 'Copiado',
    failed: 'No se pudo publicar.',
  },
}
const language = navigator.language.startsWith('es') ? 'es' : 'en'
const t = text[language]

const list = document.querySelector('#apps')
const empty = document.querySelector('#empty')
const message = document.querySelector('#message')
const template = document.querySelector('#row')
const rows = new Map()

function markCopied(row) {
  row.copy.textContent = t.copied
  clearTimeout(row.timer)
  row.timer = setTimeout(() => { row.copy.textContent = t.copy }, COPIED_FOR)
}

async function toggle(row) {
  const { port, visibility } = row.view
  message.textContent = ''
  if (visibility !== 'private') {
    draw(row, { ...row.view, visibility: 'private', url: null })
    await invoke('unpublish', { port })
    return refresh()
  }
  draw(row, { ...row.view, visibility: 'opening' })
  try {
    const copied = await invoke('publish', { port })
    await refresh()
    if (copied) markCopied(row)
  }
  catch (error) {
    await refresh()
    if (error !== 'Cancelled') message.textContent = `${t.failed} ${error}`
  }
}

function createRow() {
  const element = template.content.cloneNode(true).firstElementChild
  const find = selector => element.querySelector(selector)
  const row = {
    element,
    toggle: find('.switch'),
    name: find('strong'),
    detail: find('code'),
    public: find('.public'),
    link: find('.link'),
    copy: find('.copy'),
  }
  row.copy.textContent = t.copy
  row.toggle.addEventListener('click', () => toggle(row))
  row.link.addEventListener('click', () => invoke('open', { url: row.view.url }))
  row.copy.addEventListener('click', async () => {
    await invoke('copy', { url: row.view.url })
    markCopied(row)
  })
  return row
}

function draw(row, view) {
  row.view = view
  row.name.textContent = view.name
  row.detail.textContent = `localhost:${view.port} · ${view.running ? view.runs_on : t.stopped}`
  row.toggle.setAttribute('aria-checked', view.visibility !== 'private')
  row.toggle.setAttribute('aria-label', t.publish(view.name))
  row.public.hidden = view.visibility === 'private'
  row.link.textContent = view.url ? view.url.replace('https://', '') : t.opening
  row.link.disabled = !view.url
  row.copy.hidden = !view.url
}

let latest = 0

async function refresh() {
  const request = ++latest
  const views = await invoke('apps')
  // A newer answer already drew the list
  if (request !== latest) return
  const ports = new Set(views.map(view => view.port))
  for (const [port, row] of rows) {
    if (!ports.has(port)) {
      row.element.remove()
      rows.delete(port)
    }
  }
  views.forEach((view, index) => {
    if (!rows.has(view.port)) rows.set(view.port, createRow())
    const row = rows.get(view.port)
    draw(row, view)
    if (list.children[index] !== row.element) list.insertBefore(row.element, list.children[index])
  })
  empty.hidden = views.length > 0
}

document.documentElement.lang = language
document.querySelector('#quit').textContent = t.quit
document.querySelector('#quit').addEventListener('click', () => invoke('quit'))
empty.textContent = t.empty
window.addEventListener('focus', refresh)
setInterval(() => { if (document.hasFocus()) refresh() }, REFRESH_EVERY)
refresh()
