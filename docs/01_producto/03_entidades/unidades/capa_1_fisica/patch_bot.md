# PATCH-BOT (Dron de Cableado)
- **Capa:** 1 — Física (L1_PHYSICAL: Hardware, Energía y Cableado)
- **Rol:** Conectividad.
- **Función:** Tiende cableado físico (cobre/fibra) e instala repetidores para conectar dispositivos aislados a la red.

## Herencia, Inventario y Progresión
- Hereda stats repartibles por nivel, inventario inspeccionable con límite de espacio y Años de Servicio (`0-10`).
- Sus skills emergen y progresan al tender cableado, instalar repetidores o asegurar enlaces físicos.

## Atributos, Métodos e Integración
- **Atributos propios:** Memoria/RAM, ranuras/buses de circuito de enlace y cadencia de tendido.
- **Métodos:** `tender_cableado()`, `instalar_repetidor()` y `verificar_enlace()`.
- **Integración:** Clave para alta disponibilidad física y despliegue de plantillas `--full-topology` / `--layout-only`.
