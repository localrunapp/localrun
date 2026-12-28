# Producto, documentación y web: propuesta

Estado: **aprobada el 2026-12-22**. Precios y plan de pago son hipótesis, no están validados con usuarios.

## Posicionamiento

> Tu propio panel de túneles. Expón lo que corre en tu máquina con Cloudflare, ngrok o Pinggy, desde un solo lugar.

LocalRun no compite como otro proveedor de túneles: es el panel que los maneja todos, en tu máquina y sin cuenta. Con el
MCP (fase 4), además, un agente de IA puede publicar tu app por ti.

## Gratis y de pago

> El plan Plus se reemplaza por la [cuenta Pro](2026-12-28-cuenta-pro-design.md). La regla de esta sección sigue vigente.

Regla: **lo que corre en tu máquina es gratis y MIT para siempre; se paga por lo que LocalRun tiene que operar.**
Seguridad, MCP y proveedores nunca se cobran.

| | Community | Plus (hipótesis: US$3/mes o US$29/año) |
|---|---|---|
| Túneles, dominios propios, terminal, métricas, MCP | Sí, sin límites | Sí |
| Aviso por correo o Telegram si tu túnel se cae, medido desde afuera | – | Sí |
| Respaldo cifrado de la configuración y restauración en otra máquina | – | Sí |
| Subdominio fijo `tunombre.<dominio de LocalRun>`, sin comprar dominio | – | Segunda etapa |

Los avisos van primero: un portal caído no puede avisar que se cayó, así que el servicio externo se justifica solo. El
subdominio fijo es lo más atractivo, pero obliga a operar una red y a frenar abuso (phishing), y hay que revisar antes los
términos del proveedor. Va después de tener usuarios.

Antes de construir Plus: página de precios con lista de espera. Si nadie se anota, no se construye.

## Web

Se mantiene Docus (Nuxt) en `apps/website`: web y documentación en un solo sitio, en inglés y español.

1. **Portada:** la promesa, el comando de instalación copiable y una captura real del panel con un túnel activo.
2. **Cómo funciona:** tu app → LocalRun → proveedor → URL pública.
3. **Funciones,** solo las que existen y están probadas.
4. **MCP:** ejemplo de un agente que publica una app (cuando exista).
5. **Precios:** Community y Plus con lista de espera.
6. **Cierre:** GitHub, documentación y licencia.

Se elimina de la web actual: "99.9% Uptime" (no hay medición que lo respalde), `docker run ---notready---`, la mención a
Dockploy, los textos en español dentro de la versión en inglés y el roadmap de 2025.

## Documentación

Hoy, 9 páginas de `1.getting-started` y `2.essentials` son la plantilla de Docus, no de LocalRun: se borran.

- **Empezar:** qué es, instalación con Docker, primer túnel en 5 minutos.
- **Guías:** Cloudflare con dominio propio, ngrok, Pinggy, agente en otra máquina, terminal, DNS.
- **Referencia:** variables de entorno, puertos, API, MCP.
- **Operación:** actualizar, respaldar, recuperar la contraseña, seguridad, problemas frecuentes.
- **Proyecto:** arquitectura, `CONTRIBUTING.md`, `SECURITY.md`, licencia y changelog.

## Orden

1. Publicar lo ya hecho: push, PR y primera imagen `portal-v0.2.0`. Sin imagen, la instalación documentada no funciona.
2. Token de registro para los agentes (ver `docs/known-issues.md`).
3. Web y documentación, con capturas del panel actual.
4. UI (fase 3) y MCP (fase 4).
5. Plus, si la lista de espera lo justifica.
