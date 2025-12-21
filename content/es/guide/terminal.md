# Terminal Web

La Terminal Web proporciona una conexión SSH segura basada en navegador a tu máquina host. Esto es útil para tareas de mantenimiento rápido o comprobar el estado del sistema sin salir del panel de LocalRun.

## Características
- **Acceso Seguro**: Autenticado a través de tu sesión de LocalRun.
- **Shell Completa**: Acceso a la shell por defecto de tu host (bash, zsh, etc.).
- **Copiar/Pegar**: Soporte para operaciones de portapapeles.

## Uso
1. Haz clic en el icono de **Terminal** en la barra lateral.
2. La terminal se conectará automáticamente.
3. Escribe comandos como lo harías en una sesión SSH estándar.

> [!WARNING]
> Ten cuidado al ejecutar comandos con `sudo`. La terminal se ejecuta con los privilegios del usuario que ejecuta el servicio LocalRun.
