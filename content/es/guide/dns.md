# Gestión DNS

LocalRun simplifica la gestión de DNS integrándose directamente con tus proveedores de DNS. Esto permite la creación automática de registros cuando expones servicios.

## Proveedores Soportados

### Cloudflare
Si gestionas tu dominio en Cloudflare, LocalRun puede crear automáticamente registros `CNAME` apuntando a tus túneles.

### Namecheap
El soporte para Namecheap te permite gestionar registros para dominios registrados allí.

## Configuración

Para configurar un proveedor DNS:
1. Ve a **Configuración** > **Proveedores DNS**.
2. Selecciona tu proveedor.
3. Introduce tu **API Key** y **Secret**.
4. Haz clic en **Guardar**.

## Registros Automáticos

Al crear un servicio, puedes habilitar **Auto DNS**. Esto:
1. Creará un registro `CNAME` para tu subdominio elegido apuntando a la URL del túnel.
2. Asegurará que el registro esté proxied (para Cloudflare) si se desea.
3. Limpiará el registro cuando se elimine el servicio.
