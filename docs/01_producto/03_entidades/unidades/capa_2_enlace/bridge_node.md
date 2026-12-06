# BRIDGE-NODE (Repetidor / Puente de Enlace)
- **Capa:** 2 — Enlace y Estabilidad (L2_LINK_OPS: Tramas, Switches y Salud)
- **Rol:** Extensión de red.
- **Función:** Reenvía tramas entre segmentos cercanos o repara enlaces degradados sin necesidad de tender cable nuevo de inmediato.

## Herencia, Inventario y Progresión
- Hereda stats repartibles por nivel, inventario inspeccionable con límite de espacio y Años de Servicio (`0-10`).
- Sus skills emergen y progresan al enlazar segmentos, reenviar tramas o estabilizar conexiones.

## Atributos, Métodos e Integración
- **Atributos propios:** Memoria/RAM, ranuras/buses de circuito de enlace y alcance/capacidad de retransmisión.
- **Métodos:** `reenviar_trama()`, `enlazar_segmento()` y `estabilizar_enlace()`.
- **Integración:** Extiende el alcance visible en la topología de red y depende del estado de sus piezas y memoria.
