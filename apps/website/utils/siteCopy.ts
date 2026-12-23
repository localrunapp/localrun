const en = {
  nav: { docs: 'Docs', pricing: 'Pricing' },
  copy: 'Copy',
  copied: 'Copied',
  hero: {
    title: 'Give your localhost a public address',
    text: 'LocalRun is a tunnel dashboard that runs on your own machine. Pick a port, pick a provider, and share the link. No LocalRun account, free and open source.',
    primary: 'Publish your first app',
    secondary: 'View on GitHub',
    requirement: 'Needs Docker. Opens on localhost:3006.',
  },
  picker: {
    label: 'Choose how to publish it',
    yourApp: 'Your app',
    publicAddress: 'Public address',
    options: [
      {
        id: 'quick', name: 'Cloudflare quick', address: 'https://random-words.trycloudflare.com',
        facts: [['Account', 'Not needed'], ['Address', 'Changes on every start'], ['Password', 'Yes']],
      },
      {
        id: 'pinggy', name: 'Pinggy', address: 'https://abcde.free.pinggy.net',
        facts: [['Account', 'Not needed'], ['Address', 'Expires after 60 minutes'], ['Password', 'Yes']],
      },
    ],
  },
  screenshot: 'The services list in LocalRun: two apps published through Cloudflare, one with a password, and a stopped Pinggy tunnel.',
  uses: {
    title: 'For the moments localhost is not enough',
    items: [
      ['Show work in progress', 'Send a client the app running on your laptop. Add a password so only they get in.'],
      ['Receive webhooks', 'Point a payment or chat service at your local server and debug with real events.'],
      ['Test on a real phone', 'Open your site over HTTPS on any device, without joining it to your network.'],
    ],
  },
  status: {
    title: 'What works today',
    text: 'Tested means we checked it end to end over the internet. Beta means it is built, but we have not tested all of it yet.',
    columns: [
      { name: 'Tested', items: ['Cloudflare quick tunnels', 'Pinggy tunnels', 'Password on the public link', 'Start, stop and state sync', 'Live logs', 'REST API'] },
      { name: 'Beta', items: ['Agent for other machines', 'Browser terminal', 'Traffic metrics'] },
      { name: 'Next', items: ['Your own domain and DNS', 'ngrok', 'MCP, so AI agents can publish an app', 'New dashboard interface', 'Enrolment token for agents'] },
    ],
    link: 'See the roadmap',
  },
  local: {
    title: 'It stays on your machine',
    text: 'The dashboard, its database and your provider tokens live in a Docker volume you control. Each tunnel is its own container: stop it and the address goes dark.',
    note: 'Traffic does pass through the tunnel provider you choose.',
    link: 'Read the security notes',
  },
  closing: { title: 'Publish something in five minutes', text: 'Three commands, then a setup screen.' },
  footer: 'MIT licensed. Made in Chile.',
  pricing: {
    seoTitle: 'Pricing',
    seoDescription: 'LocalRun is free and open source. Plus is a proposed low-cost plan for the parts that need a server outside your machine.',
    title: 'What runs on your machine is free',
    text: 'That includes every tunnel, provider and security feature, with no limits. Plus is a plan we are considering for the things your own machine cannot do for itself.',
    community: {
      name: 'Community', price: 'Free', note: 'Forever, under the MIT license',
      items: ['Unlimited services and tunnels', 'Every provider, and your own domain when it ships', 'Password protection', 'Agent, terminal and metrics', 'REST API, and MCP when it ships'],
      action: 'Install LocalRun',
    },
    plus: {
      name: 'Plus', badge: 'Not built yet', price: 'US$3', period: 'a month', note: 'Or US$29 a year. Planned price, it may change.',
      items: [
        ['Outage alerts', 'We check your links from outside and write to you by email or Telegram when one goes down.'],
        ['Encrypted backup', 'Your configuration, encrypted before it leaves your machine and restored on another one.'],
        ['Fixed subdomain, later', 'A permanent address without buying a domain.'],
      ],
      action: 'Join the waitlist',
      hint: 'Opens a public GitHub issue. No payment and no email needed.',
    },
    faqTitle: 'Questions',
    faq: [
      ['Why would I pay if I host it myself?', 'You would not need to. A machine that is off cannot tell you it is off, so alerts need a server somewhere else, and that server costs money to run.'],
      ['Will free features move to Plus?', 'No. What runs on your machine stays free, and security features are never paid.'],
      ['When does Plus arrive?', 'Only if enough people ask for it. The waitlist decides whether we build it.'],
      ['Do I pay the tunnel providers?', 'Cloudflare quick tunnels and basic Pinggy tunnels are free. If you choose a paid provider plan, you pay them directly.'],
    ],
  },
}

const es: typeof en = {
  nav: { docs: 'Documentación', pricing: 'Precios' },
  copy: 'Copiar',
  copied: 'Copiado',
  hero: {
    title: 'Dale a tu localhost una dirección pública',
    text: 'LocalRun es un panel de túneles que corre en tu propia máquina. Elige un puerto, elige un proveedor y comparte el enlace. Sin cuenta de LocalRun, gratis y de código abierto.',
    primary: 'Publica tu primera app',
    secondary: 'Ver en GitHub',
    requirement: 'Necesita Docker. Se abre en localhost:3006.',
  },
  picker: {
    label: 'Elige cómo publicarla',
    yourApp: 'Tu app',
    publicAddress: 'Dirección pública',
    options: [
      {
        id: 'quick', name: 'Cloudflare rápido', address: 'https://random-words.trycloudflare.com',
        facts: [['Cuenta', 'No hace falta'], ['Dirección', 'Cambia en cada inicio'], ['Contraseña', 'Sí']],
      },
      {
        id: 'pinggy', name: 'Pinggy', address: 'https://abcde.free.pinggy.net',
        facts: [['Cuenta', 'No hace falta'], ['Dirección', 'Vence a los 60 minutos'], ['Contraseña', 'Sí']],
      },
    ],
  },
  screenshot: 'La lista de servicios de LocalRun: dos apps publicadas con Cloudflare, una con contraseña, y un túnel de Pinggy detenido.',
  uses: {
    title: 'Para cuando localhost no alcanza',
    items: [
      ['Muestra un avance', 'Envía a un cliente la app que corre en tu notebook. Ponle contraseña para que solo entre esa persona.'],
      ['Recibe webhooks', 'Apunta un servicio de pagos o de chat a tu servidor local y depura con eventos reales.'],
      ['Prueba en un teléfono real', 'Abre tu sitio con HTTPS en cualquier dispositivo, sin conectarlo a tu red.'],
    ],
  },
  status: {
    title: 'Qué funciona hoy',
    text: 'Probado: lo verificamos de punta a punta por internet. Beta: está construido, pero todavía no lo probamos completo.',
    columns: [
      { name: 'Probado', items: ['Túneles rápidos de Cloudflare', 'Túneles de Pinggy', 'Contraseña en el enlace público', 'Iniciar, detener y sincronizar', 'Logs en vivo', 'API REST'] },
      { name: 'Beta', items: ['Agente para otras máquinas', 'Terminal en el navegador', 'Métricas de tráfico'] },
      { name: 'Lo que viene', items: ['Tu propio dominio y DNS', 'ngrok', 'MCP, para que un agente de IA publique una app', 'Nueva interfaz del panel', 'Token de registro para los agentes'] },
    ],
    link: 'Ver el roadmap',
  },
  local: {
    title: 'Se queda en tu máquina',
    text: 'El panel, su base de datos y los tokens de tus proveedores viven en un volumen de Docker que tú controlas. Cada túnel es un contenedor aparte: lo detienes y la dirección deja de responder.',
    note: 'El tráfico sí pasa por el proveedor de túneles que elijas.',
    link: 'Leer las notas de seguridad',
  },
  closing: { title: 'Publica algo en cinco minutos', text: 'Tres comandos y una pantalla de configuración.' },
  footer: 'Licencia MIT. Hecho en Chile.',
  pricing: {
    seoTitle: 'Precios',
    seoDescription: 'LocalRun es gratis y de código abierto. Plus es un plan económico en evaluación para lo que necesita un servidor fuera de tu máquina.',
    title: 'Lo que corre en tu máquina es gratis',
    text: 'Eso incluye todos los túneles, proveedores y funciones de seguridad, sin límites. Plus es un plan que estamos evaluando para lo que tu máquina no puede hacer por sí sola.',
    community: {
      name: 'Community', price: 'Gratis', note: 'Para siempre, con licencia MIT',
      items: ['Servicios y túneles sin límite', 'Todos los proveedores, y tu dominio cuando esté listo', 'Protección con contraseña', 'Agente, terminal y métricas', 'API REST, y MCP cuando esté listo'],
      action: 'Instalar LocalRun',
    },
    plus: {
      name: 'Plus', badge: 'Aún no existe', price: 'US$3', period: 'al mes', note: 'O US$29 al año. Precio previsto, puede cambiar.',
      items: [
        ['Avisos de caída', 'Revisamos tus enlaces desde afuera y te escribimos por correo o Telegram cuando uno se cae.'],
        ['Respaldo cifrado', 'Tu configuración, cifrada antes de salir de tu máquina y restaurada en otra.'],
        ['Subdominio fijo, más adelante', 'Una dirección permanente sin comprar un dominio.'],
      ],
      action: 'Unirme a la lista de espera',
      hint: 'Abre un issue público en GitHub. Sin pago y sin correo.',
    },
    faqTitle: 'Preguntas',
    faq: [
      ['¿Por qué pagaría si lo alojo yo?', 'No haría falta. Una máquina apagada no puede avisar que está apagada: los avisos necesitan un servidor en otra parte, y mantenerlo cuesta dinero.'],
      ['¿Pasarán funciones gratis a Plus?', 'No. Lo que corre en tu máquina sigue gratis, y la seguridad nunca se cobra.'],
      ['¿Cuándo llega Plus?', 'Solo si suficientes personas lo piden. La lista de espera decide si lo construimos.'],
      ['¿Les pago a los proveedores de túneles?', 'Los túneles rápidos de Cloudflare y los básicos de Pinggy son gratis. Si eliges un plan pagado de un proveedor, se lo pagas directamente.'],
    ],
  },
}

export const siteCopy = { en, es }
