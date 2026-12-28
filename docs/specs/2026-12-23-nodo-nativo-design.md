# LocalRun nativo: un programa por máquina

Estado: propuesta. Reemplaza el modelo de panel central y agentes de la 0.3.0.

## Para quién

Un desarrollador con un Mac y uno o dos servidores en casa. Quiere ver todo lo que corre en sus máquinas y decidir con un clic
quién puede entrar.

## Decisiones

| Tema | Decisión |
|---|---|
| Programa | Todo en Rust: un motor compartido (`crates/localrun-core`), el comando y la app. Docker no es requisito |
| App | Tauri, un solo código para Mac, Linux y Windows. Sale primero en Mac |
| Autonomía | Cada máquina guarda su configuración y abre sus túneles. Ninguna depende de otra |
| Unión | En una dirección: el Mac administra el `nuc`, no al revés |
| Visibilidad | Privada, Mi red o Internet. Toda app parte privada |
| Instalar apps | Lo hace el agente de IA que elija la persona, por MCP. No mantenemos un catálogo |
| Dokploy | Un botón de instalación propio |
| Imagen Docker | Opcional: el mismo binario empaquetado, para NAS y Compose |

## Instalación

| Sistema | Cómo se instala | Qué se ve |
|---|---|---|
| Mac | App `.dmg` | Ventana completa con barra lateral (apps, tráfico, actividad, proveedores, MCP y ajustes); la barra de menú es solo el acceso rápido |
| Servidor Linux | Una línea en la terminal, o desde la app por SSH | Se administra desde la app o el panel web |
| Linux de escritorio | La misma app | Bandeja del sistema y panel |
| Windows | Instalador | Bandeja del sistema y panel |

La app trae el programa adentro e instala el comando `localrun`. No hace falta terminal ni Docker. Agregar un servidor desde la app
pide su dirección y usa las claves SSH que la persona ya tiene.

La app es una capa delgada: el motor corre como servicio y sigue publicando aunque se cierre la ventana.

## Uso diario

```text
curl -fsSL https://localrun.app/install | sh

localrun 5173              # internet, y copia el enlace
localrun 5173 --lan        # solo mi red
localrun ls                # todas las apps, en todas las máquinas
localrun login             # une esta máquina a las tuyas
localrun mcp               # conecta un agente de IA
```

El panel hace lo mismo que la terminal: apps agrupadas por máquina, cada una con su selector de visibilidad.

## Piezas

- **Detección:** procesos que escuchan en un puerto y, si hay Docker y la persona lo permite, contenedores. Una app se reconoce
  por su proceso o contenedor, no por su puerto.
- **Internet:** `cloudflared` como proceso vigilado, que LocalRun descarga y verifica; Pinggy por SSH desde Rust. Todo pasa por un
  proxy propio (contraseña y métricas). Si LocalRun muere, `cloudflared` se cierra con él. La dirección se entrega cuando ya existe
  en internet, no antes: abrirla muy pronto hace que el equipo recuerde que no existe.
- **Tráfico:** el proxy está entre `cloudflared` y la app, y cuenta peticiones, visitantes, errores, tiempos, rutas, países y
  dispositivos. Queda 30 días en un archivo SQLite de este equipo (`traffic.db`), por app y puerto: por minuto el último día y por
  hora los anteriores. No guarda los parámetros de las direcciones, que suelen traer secretos, ni las IP: solo una huella que sirve
  para contar visitantes. La página Tráfico suma todas las apps.
- **Revisión:** LocalRun mira cada 10 segundos si la app responde y cada minuto visita su dirección pública, saliendo a internet y
  volviendo por el túnel. Así distingue si falla la app, el nombre o el túnel, y lo confirma antes de avisar. El proxy reconoce esa
  visita por una clave: no llega a la app ni cuenta como tráfico. Con ngrok la visita es cada 30 minutos, para no gastar la cuota de
  su plan gratis. TLS no se revisa, porque el certificado es de la app, ni las direcciones con un inicio de sesión delante. Si el
  DNS del equipo no conoce el nombre, pregunta a 1.1.1.1.
- **Suspensión y cortes:** con el equipo dormido nada responde. Al despertar, LocalRun lo nota en un segundo, revisa todas las
  direcciones y espera 30 segundos antes de dar una por caída, porque los proveedores suelen reconectarse solos. Reabre el túnel
  cuyo programa se cerró, y también el que sigue abierto pero no responde, si conserva su dirección o es de Pinggy, que no se
  reconecta. Una dirección aleatoria de Cloudflare que falla no se cambia, porque rompería los enlaces compartidos. Sin internet
  espera, y tras diez intentos fallidos se rinde. No renueva los 60 minutos gratuitos de Pinggy.
- **Mantener despierto:** es opcional y viene apagado. Mientras haya túneles, pide al sistema que no se duerma solo; la pantalla sí se
  apaga y cerrar la tapa lo duerme igual. En Linux lo pide a systemd y al escritorio, porque cada uno atiende un servicio distinto.
- **Proveedores:** una o más cuentas de Cloudflare, cada una con un token. Una app puede tener una dirección fija en un dominio
  de esas cuentas. LocalRun nunca reemplaza un registro DNS que no creó, y al soltar una dirección borra solo su registro y su
  túnel. Los tokens quedan en un archivo que solo el usuario puede leer.
- **Protocolos:** cada puerto sale por HTTP, TCP, TLS o UDP, y con Cloudflare, ngrok o Pinggy. Fuera de HTTP se cuentan conexiones y
  datos. Antes de publicar, LocalRun dice qué pide el proveedor:

  | | Cloudflare | ngrok | Pinggy |
  |---|---|---|---|
  | HTTP | Gratis | Gratis con cuenta | Gratis, 60 minutos |
  | TCP | No: el visitante necesita `cloudflared` | Gratis, pero pide tarjeta | Gratis, 60 minutos |
  | TLS | No | Plan de pago | Gratis, 60 minutos |
  | UDP | No: solo Spectrum, en Enterprise | No | Gratis, 60 minutos, con su programa |

  Planes revisados el 2026-12-28; la tabla del código está en `way.rs`. La dirección gratuita de Pinggy muestra la IP pública de la
  persona. ngrok va dentro de LocalRun con su librería oficial; Pinggy usa el `ssh` del sistema.
- **Mi red:** el nodo anuncia `nombre.local` y reenvía a la app. Va sin HTTPS. Usa el puerto 80 si está libre; si no, otro.
- **Unión:** los nodos se descubren en la red y se unen con un código de un solo uso que vence. Una máquina de otra ubicación se
  agrega con su dirección de Tailscale o con la [cuenta Pro](2026-12-28-cuenta-pro-design.md); no construimos una VPN.
- **Datos:** SQLite en la carpeta del usuario. Corre como servicio del sistema, con el usuario, no como administrador.

## MCP

Hoy lo sirve la app, por HTTP en `127.0.0.1:47474`, con token y apagado de fábrica. Tiene `list_apps`, `app_traffic`,
`all_traffic`, `publish_options`, `unpublish_app` y `publish_app`; esta última espera la aprobación en LocalRun. La tabla describe el objetivo.

El agente se conecta a un solo nodo y alcanza las máquinas que ese nodo administra. Transporte: stdio con `localrun mcp`, y HTTP con
token, siempre dentro de la misma máquina.

| Herramienta | Qué hace | Permiso |
|---|---|---|
| `list_machines`, `list_apps`, `app_logs` | Leer | Siempre |
| `machine_info` | Sistema, memoria, disco, puertos ocupados, Docker | Siempre |
| `deploy_compose` | Levantar un archivo Compose en una máquina | Confirmación |
| `stop_app`, `remove_app` | Detener o quitar lo que instaló LocalRun | Confirmación |
| `set_visibility` | Privada, Mi red o Internet | Confirmación para Internet |

Reglas:

- **Sin herramienta de consola.** El agente propone un Compose y LocalRun lo muestra antes de aplicarlo. Es legible, repetible y se
  puede deshacer.
- **La confirmación ocurre en LocalRun** (panel o terminal), no en el agente. Los logs y los nombres de apps pueden traer texto que
  intente darle órdenes.
- **LocalRun señala lo riesgoso** en un Compose: modo privilegiado, socket de Docker, carpetas del sistema, red del host.
- **Los archivos quedan** en `~/localrun/apps/<nombre>/compose.yml`. Sin LocalRun, la app sigue funcionando.
- `remove_app` conserva los volúmenes; borrar datos se pide aparte.
- Cada acción de un agente queda registrada.

`deploy_compose` necesita Docker en la máquina de destino. Si falta, LocalRun ofrece instalarlo.

## Botón de Dokploy

Aparece en cada máquina Linux. Ejecuta el instalador oficial, después de comprobar:

| Comprobación | Motivo |
|---|---|
| Linux, fuera de un contenedor, con administrador | El instalador no admite macOS ni contenedores |
| 2 GB de RAM y 30 GB de disco | Mínimo de su documentación |
| Puertos 80, 443 y 3000 libres | Falla si alguno está ocupado |
| Docker sin un Swarm activo | El instalador ejecuta `docker swarm leave --force`, que desarma el existente |

Si algo falla, el botón dice qué y no ejecuta nada. Antes de instalar muestra el comando y pide confirmación. Si LocalRun usa el
puerto 80, lo libera y sus direcciones `.local` pasan a otro puerto.

LocalRun corre sin administrador y el instalador lo exige. Al instalar LocalRun en Linux, que ya pide `sudo` una vez, se puede
aceptar un permiso limitado a esta acción. Sin ese permiso, el botón muestra el comando para ejecutarlo en el servidor. El MCP no
puede usar ese permiso.

Al terminar, Dokploy aparece como una app con enlace a su panel, y lo que despliegue se detecta como cualquier contenedor.
LocalRun no lo actualiza ni lo desinstala.

En un Mac, el botón pide elegir una de las máquinas Linux unidas.

## Etapas

Cada una se puede usar por sí sola.

1. **Motor mínimo:** `localrun 5173`, con Cloudflare, sin Docker. Se compila para los tres sistemas desde el inicio.
2. **App de Mac:** detecta las apps, las publica con un interruptor y muestra el panel. Es la primera versión para el público.
3. **Servidores Linux:** instalación en una línea o desde la app, y unión de máquinas.
4. **MCP**, que alcanza todas las máquinas unidas.
5. **Botón de Dokploy** en los servidores Linux.
6. **Windows y Linux de escritorio.**
7. **Cuenta Pro**, con sus propias etapas.

La app necesita una cuenta de desarrollador de Apple para abrirse sin advertencias. Hasta tenerla se prueba sin firmar.

## Qué pasa con lo actual

- `apps/frontend`: se adapta a la vista por máquinas.
- `apps/tunnel-agent` (Go): se reescribe en Rust. Son 535 líneas.
- `apps/backend` (Python) y `apps/cli` (Node): se retiran al terminar la etapa 3. La 0.3.0 sigue disponible hasta entonces.

## Fuera de alcance

Catálogo de apps, VPN propia y permisos entre varias personas.

## Por resolver

- En Windows, cómo cerrar `cloudflared` si LocalRun muere de golpe.
