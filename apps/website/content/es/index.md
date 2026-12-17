---
seo:
  title: LocalRun Portal - Expone tu servidor local
  description: La solución todo-en-uno para tunelizar de forma segura tus aplicaciones locales, gestionar acceso SSH y desplegar servicios con un solo clic.
navigation: false
---

::custom-hero
---
version: v1.0
title: Tu servidor local, con experiencia de VPS
description: La forma más rápida y ordenada de administrar tus túneles y servicios locales, con enlaces listos en segundos y todo bajo control.
primaryButton:
  text: Comenzar
  to: /es/guide/intro
secondaryButton:
  text: Ver Documentación
  to: /es/guide/intro
dockerCommand: docker run -d --restart unless-stopped -p 3006:3006 -v /var/run/docker.sock:/var/run/docker.sock -v localrun-data:/app/data --privileged localrun/localrun:latest
---
::

::stats-section
---
stats:
  - value: 99.9%
    label: Uptime
  - value: 1-Click
    label: Configuración
  - value: Seguro
    label: Por Defecto
---
::

::features-section
---
title: Características Poderosas
subtitle: Todo lo que necesitas para gestionar tu servidor local
features:
  - icon: i-lucide-calendar
    title: Configuración con Un Clic
    description: Configuración inicial del servidor en un solo clic e instalación automática de Dockploy.
  - icon: i-lucide-code
    title: Terminal Web
    description: Terminal SSH integrada directamente en el panel. Administra tu servidor sin salir del navegador.
  - icon: i-lucide-shield
    title: Túneles Seguros
    description: Creación de túneles temporales y permanentes con Cloudflare y Ngrok. Gestión de estado en tiempo real.
  - icon: i-lucide-globe
    title: Gestión DNS
    description: Conexión con proveedores DNS, creación automática de registros A y CNAME, y asignación de subdominios.
  - icon: i-lucide-mail
    title: Acceso SSH
    description: Configuración y administración segura de acceso SSH. Todo desde un panel único.
  - icon: i-lucide-shield-check
    title: Control de Servicios
    description: Vista de servicios básicos del servidor con controles de start/stop/restart.
---
::

::architecture-diagram
::
