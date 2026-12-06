# Topología de Red y Administración CLI / GUI (RTS)

## Dispositivo Visualizador y Consola de Red
- El jugador debe ensamblar el hardware del dispositivo visualizador y cargarle su referencia funcional base para encenderlo.
- La programación interna de bajo nivel del dispositivo está bloqueada; el jugador únicamente puede personalizar el diseño de su interfaz visual.

## Separación Estricta: GUI Visual + CLI Operativa
- **GUI (Solo Visualización):** Al encender el dispositivo, muestra una vista tipo Packet Tracer en tiempo real con nodos conectados, puertos activos, estado físico del hardware, dominio de VLANs y alcance de red.
- **CLI (Única Vía de Configuración):** Toda configuración lógica se ejecuta exclusivamente mediante comandos de consola (`IPv4`/`IPv6`, estático/`DHCP`, `DNS`, `VLANs`, `TRUNK`, `STP`, `VPN`, `SSH`, `TELNET`).

## Alcance, Puertos y Acceso Remoto
- Solo se visualizan y administran dispositivos enlazados físicamente mediante puertos activos o accesibles por ruta de red válida.
- Para configurar nodos distantes desde la consola, deben tener acceso remoto habilitado (`SSH` o `TELNET`) y conectividad efectiva sin bloqueos de VLAN/TRUNK ni caídas por hardware `DAÑADO`.
