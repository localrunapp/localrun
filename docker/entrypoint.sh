#!/bin/sh
set -e

# Ensure log directory exists and has proper permissions
mkdir -p /data/localrun/logs
chown -R localrun:localrun /data/localrun

# The host decides which group owns the mounted Docker socket: join it so the
# unprivileged backend can create tunnel containers
SOCK=/var/run/docker.sock
if [ -S "$SOCK" ]; then
    SOCK_GID=$(stat -c '%g' "$SOCK")
    SOCK_GROUP=$(getent group "$SOCK_GID" | cut -d: -f1)
    if [ -z "$SOCK_GROUP" ]; then
        SOCK_GROUP=docker-host
        addgroup -S -g "$SOCK_GID" "$SOCK_GROUP"
    fi
    addgroup localrun "$SOCK_GROUP" 2>/dev/null || true
fi

# Start supervisor
exec /usr/bin/supervisord -c /etc/supervisor/conf.d/supervisord.conf
