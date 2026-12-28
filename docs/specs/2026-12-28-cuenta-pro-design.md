# Cuenta Pro: administrar varios equipos

Estado: pospuesta el 2026-12-28. LocalRun no opera servicios propios; se retoma solo si hay uso real que lo pida. Completa [LocalRun nativo](2026-12-23-nodo-nativo-design.md) y reemplaza el plan Plus de
[Producto, documentación y web](2026-12-22-producto-web-docs-design.md). Los precios son hipótesis, no están validados.

## Para quién

Alguien con varios equipos en distintos lugares: su Mac, un servidor en casa y otro donde un amigo. Quiere verlos juntos, publicar
o cerrar una app en cualquiera, y que su agente de IA los alcance todos, sin VPN y sin abrir puertos.

## Decisiones

| Tema | Decisión |
|---|---|
| Autonomía | Cada equipo guarda su configuración y abre sus túneles. Si el servidor central cae, solo se pierde la administración a distancia |
| Conexión | Cada equipo abre una conexión saliente al servidor central (el *hub*) y la mantiene |
| Confianza | El hub transporta mensajes cifrados entre los equipos. No puede leerlos ni crear órdenes |
| Tráfico | El de las apps va del equipo a Cloudflare. Nunca pasa por el hub |
| Agentes de IA | Se conectan al MCP local de un equipo, y ese equipo alcanza a los demás |
| Código | El hub es Rust y MIT (`crates/localrun-hub`). Cualquiera puede instalar el suyo |
| Qué se cobra | Que LocalRun opere el hub |

## Alternativas

| Opción | A favor | En contra |
|---|---|---|
| **Hub que solo transporta (elegida)** | Si lo atacan, nadie obtiene el control de los equipos. Es barato | No hay panel web de la granja: se usa la app |
| Hub que administra | Panel web y MCP en la nube, más simple de construir | Quien tome el hub puede publicar cualquier app de todos los clientes |
| Sin hub, solo Tailscale | No hay nada que operar | Exige instalar y entender otra herramienta |

La primera además permite unir equipos de la misma red sin hub: es el mismo protocolo, sin intermediario.

## Cómo se une un equipo

**El primero.** Inicias sesión con tu correo desde la app. El equipo crea sus claves y pasa a ser de confianza. La app te da un
código de recuperación para guardar.

**Los siguientes:**

1. En el equipo nuevo ejecutas `localrun login` (o usas la app) y ves un código que vence en 10 minutos.
2. En un equipo de confianza aparece «`nuc` quiere unirse». Escribes ahí el código.
3. Eliges si ese equipo solo se deja administrar, o si también administra a los demás.
4. El equipo de confianza firma las claves del nuevo.

El código tiene dos partes: una le dice al hub qué equipos juntar, y la otra es secreta y nunca viaja. Con la secreta, ambos equipos
comprueban las claves del otro mediante un intercambio con contraseña (PAKE, como SPAKE2), que no permite probar combinaciones sin
que se note. Cada código admite un solo intento. Así el hub no puede colar un equipo propio. **Entrar al correo de alguien tampoco basta:** permite ver que la cuenta existe, no controlar los equipos.

**Si se pierden todos los equipos de confianza,** el código de recuperación permite agregar uno nuevo. Sin ese código la cuenta
empieza de cero; los equipos siguen funcionando y hay que unirlos otra vez, uno por uno.

**Quitar un equipo** se hace desde uno de confianza. La baja va firmada y los demás dejan de aceptarlo cuando la reciben.

## Permisos

| Papel | Ve los equipos | Da órdenes | Une y quita equipos |
|---|---|---|---|
| Administrado (servidores) | No | No | No |
| De confianza (tu Mac) | Sí | Sí | Sí |

Un servidor comprometido no alcanza a los demás. Todo equipo nuevo parte como administrado.

Cada equipo decide además qué acepta: todo, o solo dejarse ver. Eso se cambia únicamente en ese equipo, para casos como el servidor
de un amigo.

## Qué viaja

Las mismas acciones que hoy tiene el motor: listar apps, tráfico, actividad, publicar, cerrar y cambiar la dirección. No hay consola
remota ni acceso a archivos.

- Dos equipos abren una sesión cifrada de extremo a extremo con Noise, sobre la conexión al hub.
- Cada orden lleva un identificador y vence en 30 segundos. Repetirla no la ejecuta dos veces.
- El hub no guarda órdenes. Si el equipo está desconectado, la app lo dice en ese momento.
- Los equipos indican la versión del protocolo. Si no coincide, se puede ver el equipo y se pide actualizarlo.

## Qué guarda el hub

| Dato | ¿El hub lo puede leer? |
|---|---|
| Correo, estado del pago | Sí |
| Claves públicas, papel y firma de cada equipo | Sí |
| Cuándo se conecta cada equipo y desde qué IP | Sí. La IP no se guarda |
| Nombre del equipo, apps y direcciones | No |
| Respaldo de la configuración | No |
| Historial de métricas | No |
| Tokens de Cloudflare | No. No salen del equipo, salvo dentro del respaldo si la persona lo elige |

El respaldo y el historial se cifran con una clave de la cuenta que solo tienen los equipos de confianza y el código de
recuperación. Un equipo administrado cifra para ellos, pero no puede leer lo de los demás. Al quitar un equipo de confianza, esa
clave se cambia para lo que se guarde después.

**Excepción, y es voluntaria:** para avisar que una dirección dejó de responder, el hub tiene que visitarla. Al activar ese aviso,
la persona le entrega esa dirección. El aviso de equipo desconectado no necesita nada más.

## En la app

- **Apps:** la misma tabla, agrupada por equipo. Con un solo equipo se ve como hoy.
- **Equipos** (nuevo): estado, versión, papel, unir y quitar.
- **Detalle de una app:** igual, con el nombre del equipo. Un equipo desconectado muestra lo último que se supo y desde cuándo.
- **Ajustes:** la cuenta, el código de recuperación y la dirección del hub, para quien usa el suyo.

En la terminal: `localrun login`, `localrun ls` con todos los equipos, y `localrun 5173 --on nuc`.

## MCP

El agente sigue conectado a `127.0.0.1` en tu Mac. Se agrega `list_machines`, y las demás herramientas aceptan el equipo.

- La aprobación para publicar aparece en el equipo donde está el agente, y nombra el equipo de destino.
- Un equipo administrado solo ofrece por MCP sus propias apps.
- Los agentes que viven en la nube no alcanzan `127.0.0.1`. Darles acceso obliga a que el hub pueda dar órdenes, así que queda fuera.

## Gratis y Pro

| | Gratis | Pro (hipótesis: US$3 al mes o US$29 al año) |
|---|---|---|
| Un equipo: túneles, dominios, métricas y MCP | Sí | Sí |
| Varios equipos en la misma red o con Tailscale | Sí | Sí |
| Varios equipos en cualquier lugar | Con tu propio hub | Sí, sin instalar nada |
| Aviso de equipo o dirección caída | Con tu propio hub | Sí |
| Historial de métricas de cada equipo, 30 días | Sí | Sí |
| Historial de todos los equipos juntos, aunque estén apagados | Con tu propio hub | Sí |
| Respaldo cifrado | Con tu propio hub | Automático |

Cumple la regla anterior: lo que corre en tus equipos es gratis, y se paga por lo que LocalRun opera. Seguridad, MCP y proveedores
no se cobran.

Si se deja de pagar, los túneles y direcciones siguen igual. Se pierde la administración a distancia, y el respaldo se conserva 90
días para descargarlo.

## Piezas

| Pieza | Qué hace |
|---|---|
| `crates/localrun-link` | Claves, unión, sesiones cifradas y mensajes. Sirve con hub y sin él |
| `crates/localrun-hub` | Cuentas, conexiones, transporte, datos cifrados y avisos. Un binario con SQLite |
| Servicio de LocalRun | El motor corre aunque la ventana esté cerrada o el servidor no tenga pantalla. **Requisito previo** |

El cobro vive aparte del hub público, que solo consulta si la cuenta está activa.

## Si algo falla

| Caso | Qué pasa |
|---|---|
| Cae el hub | Los túneles siguen. Los equipos reintentan con esperas crecientes y al azar, para no llegar todos juntos |
| Un equipo pierde internet | Sale como desconectado tras 60 segundos |
| Atacan el hub | Pueden cortar el servicio y ver los datos de la columna «Sí». No pueden leer ni ordenar |
| Roban el Mac | Se quita desde otro equipo de confianza o con el código de recuperación |
| Alguien abusa del hub | Límites por cuenta de equipos, mensajes y tamaño |

## Cómo se prueba

- **Protocolo:** un hub malicioso en las pruebas que altera, repite, reordena y retiene mensajes, y que intenta colar un equipo.
- **Permisos:** un equipo administrado y uno quitado intentan dar cada orden.
- **Real:** el Mac y un servidor Linux en redes distintas, cortando el hub a mitad de una orden.
- **Antes de cobrar:** una revisión externa del protocolo de unión.

## Etapas

1. **Servicio** en Mac y Linux, e instalación en Linux con una línea.
2. **Unión en la misma red** o por Tailscale, con la vista por equipos y el MCP. Ya es útil y es gratis.
3. **Hub propio:** lo usamos nosotros primero.
4. **Pro:** el hub operado por LocalRun, con avisos, respaldo, historial y cobro.

La página de precios con lista de espera puede salir desde ahora. La etapa 4 se construye solo si hay interés.

## Fuera de alcance

Equipos compartidos entre varias personas, panel web de la granja, agentes en la nube, consola remota y app para el teléfono.

## Por resolver

- Con qué empresa se cobra. Conviene una que se encargue de los impuestos de cada país.
- Límite de equipos de Pro. Depende del costo real por conexión, que se mide en la etapa 3.
