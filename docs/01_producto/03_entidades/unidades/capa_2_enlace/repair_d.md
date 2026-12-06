# REPAIR-D (Técnico de Campo / Watchdog)
- **Capa:** 2 — Enlace y Estabilidad (L2_LINK_OPS: Tramas, Switches y Salud)
- **Rol:** Mantenimiento.
- **Función:** Patrulla sectores, repara daño físico, disipa sobrecalentamiento y reinicia hardware o enlaces bloqueados.

## Herencia, Inventario y Progresión
- Hereda stats repartibles por nivel, inventario inspeccionable con límite de espacio y Años de Servicio (`0-10`).
- Sus skills emergen y progresan al diagnosticar fallos, reparar piezas/enlaces o disipar calor.

## Atributos, Métodos e Integración
- **Atributos propios:** Memoria/RAM, ranuras/buses de circuito de diagnóstico/mantenimiento y precisión de reparación.
- **Métodos:** `diagnosticar_fallo()`, `reparar_pieza()` y `reiniciar_modulo()` evaluando integridad (`INTACTO`, `DEGRADADO`, `DAÑADO`).
- **Integración:** Mantiene la salud física y de enlace de sectores y unidades; su rendimiento se beneficia de un cableado ordenado.
