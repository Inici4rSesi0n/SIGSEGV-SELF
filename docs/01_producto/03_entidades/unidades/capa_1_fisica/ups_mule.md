# UPS-MULE (Unidad de Energía)
- **Capa:** 1 — Física (L1_PHYSICAL: Hardware, Energía y Cableado)
- **Rol:** Soporte eléctrico.
- **Función:** Respaldo eléctrico móvil o dedicado que mantiene operativos nodos críticos ante cortes de suministro.

## Herencia, Inventario y Progresión
- Hereda stats repartibles por nivel, inventario inspeccionable con límite de espacio y Años de Servicio (`0-10`).
- Sus skills emergen y progresan al respaldar nodos, gestionar cargas de energía o asistir en traslados.

## Atributos, Métodos e Integración
- **Atributos propios:** Memoria/RAM, ranuras/buses de circuito energético y capacidad de respaldo.
- **Métodos:** `respaldar_nodo()`, `transferir_carga()` y `reportar_autonomia()`.
- **Integración:** Sostiene alta disponibilidad (`HIGH_AVAILABILITY`) en nodos críticos y sectores exigentes.
