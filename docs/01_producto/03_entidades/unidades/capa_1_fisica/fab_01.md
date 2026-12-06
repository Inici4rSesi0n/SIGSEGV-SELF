# FAB-01 (Ensamblador)
- **Capa:** 1 — Física (L1_PHYSICAL: Hardware, Energía y Cableado)
- **Rol:** Ensamblaje.
- **Función:** Fabrica unidades de apoyo y monta racks, servidores, switches o routers dentro o fuera de los recintos.

## Herencia, Inventario y Progresión
- Hereda stats repartibles por nivel, inventario inspeccionable con límite de espacio y Años de Servicio (`0-10`).
- Sus skills emergen y progresan al ensamblar piezas, fabricar unidades base o procesar lotes.

## Atributos, Métodos e Integración
- **Atributos propios:** Memoria/RAM, ranuras/buses de circuito de fabricación y capacidad de cola/ensamblaje.
- **Métodos:** `ensamblar_pieza()`, `fabricar_unidad_base()` y `reportar_faltantes()` (`missing_hardware`).
- **Integración:** Opera con esquemas de circuito y plantillas de software; la sobrecarga de rutinas afecta ritmo y temperatura.
