# Visión del Producto: SIGSEGV: SELF (Alcance Final)
El objetivo final de SIGSEGV: SELF es un simulador de gestión y supervivencia con una dualidad única: **Realidad (RPG) vs. Red (RTS)**.
## 1. El Mundo (RPG 2D)
- **Exploración Planetaria:** Mapa tipo ARK con sectores de riesgo (Bajo, Intermedio, Alto, Catastrófico).
- **Infraestructura:** Construcción de bases, gestión térmica, cableado estructurado y ensamblaje de hardware.
- **Identidad de Unidades:** Las unidades tienen módulos de almacenamiento físico (discos) que guardan su experiencia y pueden ser trasplantados. Si el chasis muere, el disco puede recuperarse.
## 2. Combate y Hackeo (Pendiente de Definición)
- Aún no se han definido los tipos de enemigos, sus facciones ni sus comportamientos.
- Cuando se definan, se implementará el sistema de estados (`ACTIVE`, `DISABLED`, `HACKED`, `DESTROYED`) y el combate visual.
## 3. La Red (RTS)
- **Topología Visual:** Vista tipo *Packet Tracer* para gestionar switches, routers, VLANs y enlaces.
- **Consola CLI:** Configuración lógica exclusiva mediante comandos (IPv4, DNS, STP, VPN).
- **Interdependencia:** Si un servidor físico es destruido o se sobrecalienta en el mapa RPG, el nodo cae en la red RTS.
## 4. Economía y Progresión
- **Recursos:** Chatarra, Silicio, Cobre, Celdas de Energía. Desgaste físico de piezas (`INTACTO`, `DEGRADADO`, `DAÑADO`).
- **Progresión:** Escalado del nivel 1 al 100 con stats repartibles (CPU, I/O, Térmica, Ancho de Banda). Skills emergentes por actividad.
- **Fábricas y Automatización:** Uso del IDE integrado para programar rutinas y automatizar la producción de unidades.
