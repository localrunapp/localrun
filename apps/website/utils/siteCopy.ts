const en = {
  nav: { docs: 'Docs' },
  download: {
    action: 'Download for',
    requirement: 'Early version. macOS 12 or later, or a 64-bit Linux PC.',
    help: 'How to install it',
    more: 'Other files',
  },
  hero: {
    title: 'Give your localhost a public address',
    text: 'LocalRun is an app that lists what runs on your computer and publishes it with a switch. It checks that each address really works. No LocalRun account, free and open source.',
  },
  picker: {
    label: 'Choose how to publish it',
    yourApp: 'Your app',
    publicAddress: 'Public address',
    options: [
      {
        id: 'domain', name: 'Your domain', address: 'https://shop.your-domain.com',
        facts: [['Account', 'Cloudflare, free'], ['Address', 'Always the same'], ['Protocols', 'HTTP']],
      },
      {
        id: 'quick', name: 'Cloudflare', address: 'https://random-words.trycloudflare.com',
        facts: [['Account', 'Not needed'], ['Address', 'Changes every time'], ['Protocols', 'HTTP']],
      },
      {
        id: 'pinggy', name: 'Pinggy', address: 'tcp://abcde.run.pinggy-free.link:40123',
        facts: [['Account', 'Not needed'], ['Address', 'Closes after 60 minutes'], ['Protocols', 'HTTP, TCP, TLS and UDP']],
      },
    ],
  },
  screenshot: 'The Apps page in LocalRun: your computer on the left, the internet on the right, and two published apps joined by a dashed line.',
  uses: {
    title: 'For the moments localhost is not enough',
    items: [
      ['Show work in progress', 'Send a client the app running on your laptop, and close it when you finish.'],
      ['Receive webhooks', 'Point a payment or chat service at your computer and debug with real events.'],
      ['Test on a real phone', 'Scan the QR code and open your site over HTTPS on any device, without joining it to your network.'],
      ['Ask your AI agent', 'Claude Code, Cursor, VS Code or Codex can publish an app and give you the link. LocalRun asks you first.'],
    ],
  },
  status: {
    title: 'What works today',
    text: 'Tested means we checked it over the internet. Beta means it is built, but we have not tested all of it yet.',
    columns: [
      { name: 'Tested', items: ['The app on Mac', 'Cloudflare, with random addresses or your domain', 'Pinggy with HTTP, TCP and UDP', 'Checks from the internet, and lost tunnels opened again', 'Traffic of each app'] },
      { name: 'Beta', items: ['The app on Linux', 'ngrok', 'Pinggy Pro and TLS', 'MCP server for AI agents'] },
      { name: 'Next', items: ['A password for the link', 'A Mac app that opens without a warning', 'A Windows installer'] },
    ],
    link: 'See the roadmap',
  },
  local: {
    title: 'It stays on your computer',
    text: 'LocalRun has no server. Your apps, the traffic history and the tokens of your providers stay on your computer. Turn off the switch and the address goes dark.',
    note: 'Traffic does pass through the tunnel provider you choose.',
    link: 'Read the security notes',
  },
  closing: { title: 'Publish something in five minutes', text: 'Install the app, turn on a switch and share the link.' },
  footer: 'MIT licensed. Made in Chile.',
}

const es: typeof en = {
  nav: { docs: 'Documentación' },
  download: {
    action: 'Descargar para',
    requirement: 'Versión temprana. macOS 12 o posterior, o un PC Linux de 64 bits.',
    help: 'Cómo instalarla',
    more: 'Otros archivos',
  },
  hero: {
    title: 'Dale a tu localhost una dirección pública',
    text: 'LocalRun es una app que muestra lo que corre en tu computador y lo publica con un interruptor. Comprueba que cada dirección de verdad funcione. Sin cuenta de LocalRun, gratis y de código abierto.',
  },
  picker: {
    label: 'Elige cómo publicarla',
    yourApp: 'Tu app',
    publicAddress: 'Dirección pública',
    options: [
      {
        id: 'domain', name: 'Tu dominio', address: 'https://tienda.tu-dominio.com',
        facts: [['Cuenta', 'Cloudflare, gratis'], ['Dirección', 'Siempre la misma'], ['Protocolos', 'HTTP']],
      },
      {
        id: 'quick', name: 'Cloudflare', address: 'https://random-words.trycloudflare.com',
        facts: [['Cuenta', 'No hace falta'], ['Dirección', 'Cambia cada vez'], ['Protocolos', 'HTTP']],
      },
      {
        id: 'pinggy', name: 'Pinggy', address: 'tcp://abcde.run.pinggy-free.link:40123',
        facts: [['Cuenta', 'No hace falta'], ['Dirección', 'Se cierra a los 60 minutos'], ['Protocolos', 'HTTP, TCP, TLS y UDP']],
      },
    ],
  },
  screenshot: 'La página Apps de LocalRun: tu computador a la izquierda, internet a la derecha y dos apps publicadas unidas por una línea punteada.',
  uses: {
    title: 'Para cuando localhost no alcanza',
    items: [
      ['Muestra un avance', 'Envía a un cliente la app que corre en tu notebook y ciérrala cuando termines.'],
      ['Recibe webhooks', 'Apunta un servicio de pagos o de chat a tu computador y depura con eventos reales.'],
      ['Prueba en un teléfono real', 'Escanea el código QR y abre tu sitio con HTTPS en cualquier dispositivo, sin conectarlo a tu red.'],
      ['Pídeselo a tu agente de IA', 'Claude Code, Cursor, VS Code o Codex pueden publicar una app y darte el enlace. LocalRun te pregunta antes.'],
    ],
  },
  status: {
    title: 'Qué funciona hoy',
    text: 'Probado: lo verificamos por internet. Beta: está construido, pero todavía no lo probamos completo.',
    columns: [
      { name: 'Probado', items: ['La app en Mac', 'Cloudflare, con direcciones aleatorias o tu dominio', 'Pinggy con HTTP, TCP y UDP', 'Revisión desde internet y túneles perdidos que se reabren', 'Tráfico de cada app'] },
      { name: 'Beta', items: ['La app en Linux', 'ngrok', 'Pinggy Pro y TLS', 'Servidor MCP para agentes de IA'] },
      { name: 'Lo que viene', items: ['Contraseña para el enlace', 'Una app de Mac que se abra sin advertencias', 'Un instalador para Windows'] },
    ],
    link: 'Ver el roadmap',
  },
  local: {
    title: 'Se queda en tu computador',
    text: 'LocalRun no tiene servidor. Tus apps, el historial de tráfico y los tokens de tus proveedores quedan en tu computador. Apagas el interruptor y la dirección deja de responder.',
    note: 'El tráfico sí pasa por el proveedor de túneles que elijas.',
    link: 'Leer las notas de seguridad',
  },
  closing: { title: 'Publica algo en cinco minutos', text: 'Instala la app, enciende un interruptor y comparte el enlace.' },
  footer: 'Licencia MIT. Hecho en Chile.',
}

export const siteCopy = { en, es }
