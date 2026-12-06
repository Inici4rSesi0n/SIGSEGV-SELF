# SCRAP-D (Recolector / Desguazador)
- **Capa:** 1 — Física (L1_PHYSICAL: Hardware, Energía y Cableado)
- **Rol:** Logística.
- **Función:** Extrae chatarra electrónica, silicio, cables y celdas de energía para abastecer las obras.

## Herencia, Inventario y Progresión
- Hereda stats repartibles por nivel (priorizando Carga/Buffer I/O y Estabilidad Térmica en sectores de alto riesgo), inventario inspeccionable visible al jugador y Años de Servicio (`0-10`).
- Sus skills emergen y progresan al extraer minerales, recolectar restos o desguazar piezas.

## Atributos, Métodos e Integración
- **Atributos propios:** Memoria/RAM, ranuras/buses de circuito de extracción y capacidad de carga/bodega.
- **Métodos:** `extraer_recurso()`, `desguazar_pieza()` y `transportar_insumos()` respetando estado de integridad (`INTACTO`, `DEGRADADO`, `DAÑADO`).
- **Integración:** Abastece obras, almacenes y fábricas en sectores de Riesgo Bajo a Catastrófico.
