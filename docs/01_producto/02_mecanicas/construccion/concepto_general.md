# Concepto General: Infraestructura Física, Control y Colisiones
En la capa de Realidad (RPG 2D), las construcciones son sectores o habitaciones funcionales que protegen el hardware y optimizan el rendimiento de los dispositivos alojados en su interior (servidores, routers, switches, terminales).

## Cámara y Controles en Capa 1
- **Cámara tipo *Albion Online*:** Sigue el desplazamiento de `PID 404 / SELF` por el sector del planeta.
- **Teclado y ratón:** Predominio de teclado en Capa 1 (desplazamiento, interacción directa, atajos, consola e IDE) y uso del ratón en el trazado y ajuste de planos (blueprints) tipo *Los Sims*.

## Colisión Sólida entre Unidades
- Las unidades ocupan espacio físico en el mapa y **no pueden atravesarse entre sí**; muros y estructuras sólidas también bloquean el paso y exigen rodear o gestionar rutas y prioridades de celda.

## Sinergia Realidad <-> Red (RTS)
Construir, mejorar o perder un sector físico impacta directamente en la estabilidad térmica, latencia, tolerancia a fallos y superficie de ataque de los nodos visibles en la topología de red estratégica (RTS).

## Restricción por Disponibilidad de Unidades (Por Rol)
El jugador diseña planos (blueprints) al estilo *Los Sims*, pero la ejecución está condicionada a la disponibilidad real de unidades especializadas:
- Modelar/construir habitaciones y muros requiere al menos un `BUILD-01` activo.
- Instalar racks, servidores y hardware requiere disponibilidad de `FAB-01`.
- Tender cableado y enlazar nodos a la red requiere disponibilidad de `PATCH-BOT`.
- Si no hay unidades operativas para una etapa, el plano queda bloqueado si hay `0` unidades o en espera (`QUEUED_NO_UNIT`) hasta que se libere o fabrique la unidad requerida.
