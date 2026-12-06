# BUILD-01 (Constructor)
- **Capa:** 1 — Física (L1_PHYSICAL: Hardware, Energía y Cableado)
- **Rol:** Obra civil.
- **Función:** Levanta estructuras arquitectónicas (muros, puertas, chasis de sala y puntos de montaje).

## Herencia, Inventario y Progresión
- Hereda stats repartibles por nivel (Ejecución/CPU, Carga/Buffer I/O, Estabilidad Térmica, Concurrencia/Ancho de Banda), inventario inspeccionable con límite de espacio y Años de Servicio (`0-10`).
- Sus skills emergen y progresan al ejecutar obra civil, colocación de bloques o montaje estructural.

## Atributos, Métodos e Integración
- **Atributos propios:** Memoria/RAM, ranuras/buses de circuito y velocidad base de obra.
- **Métodos:** `reclamar_celda()`, `colocar_bloque()` (respetando `OPEN_GHOST`, `CLAIMED_BY_UNIT`, `CLAIMED_BY_PLAYER`, `BUILT`) y `montar_modulo()`.
- **Integración:** Compatible con plantillas de software; acumular rutinas compite por memoria y puede saturar la unidad.
