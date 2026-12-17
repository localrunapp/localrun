# Túneles

LocalRun te permite exponer tus servicios locales a internet usando túneles seguros. Soportamos múltiples proveedores para darte flexibilidad y redundancia.

## Proveedores Soportados

### Cloudflare
Los túneles de Cloudflare (anteriormente Argo Tunnel) proporcionan una forma segura de conectar tus recursos a Cloudflare sin una dirección IP públicamente enrutada.

- **Protocolo**: HTTP, HTTPS, TCP, SSH, RDP
- **Autenticación**: Cloudflare Access (opcional)
- **Configuración**: Requiere una cuenta de Cloudflare y un dominio configurado.

### Ngrok
Ngrok es un servicio de túneles popular que proporciona URLs públicas para exponer tu servidor web local.

- **Protocolo**: HTTP, TCP, TLS
- **Características**: Inspección de peticiones, repetición y autenticación.
- **Configuración**: Requiere un token de autenticación de Ngrok.

## Creando un Túnel

1. Navega a la página de **Servicios**.
2. Haz clic en **Crear Servicio**.
3. Selecciona tu **Proveedor** deseado (Cloudflare o Ngrok).
4. Elige el **Protocolo** (ej. HTTP).
5. Introduce el **Puerto Local** en el que se ejecuta tu servicio.
6. (Opcional) Configura un **Subdominio** o **Dominio** personalizado.
7. Haz clic en **Crear**.

Tu túnel se iniciará automáticamente y se te proporcionará una URL pública para acceder a tu servicio.
