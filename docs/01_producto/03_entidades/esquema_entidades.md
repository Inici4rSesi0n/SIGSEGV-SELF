# Esquema Estándar de Entidades (`03_entidades/`)

## Principio Sin Redundancia
Cada ficha combina una descripción breve, herencia del modelo base (`modelo_base_stats_inventario.md`), atributos propios, métodos y reglas de interacción con circuitos, software y sectores de riesgo. Las fórmulas globales viven en `02_mecanicas/` y los ítems base en `economia/` y `dispositivos/`.

## 1. Unidades (`unidades/`)
- **Descripción breve:** Rol operativo, capa del sistema y uso en sectores de riesgo.
- **Herencia y progresión:** Stats base heredados y mejorables por nivel, inventario inspeccionable con límite de espacio, skills emergentes por actividad y Años de Servicio (`0-10`).
- **Atributos propios:** Capacidad de memoria/RAM, ranuras/buses de circuito y velocidad/techo operativo.
- **Métodos:** Acciones propias de la unidad (ej. `colocar_bloque()`, `reclamar_celda()`, `extraer_recurso()`, `montar_modulo()`, `reparar_pieza()`, `transmitir_enlace()`).
- **Integración:** Compatibilidad con plantillas de software, riesgo de saturación multirrol y reporte de `missing_hardware`.

## 2. Dispositivos y Hardware (`dispositivos/`)
- **Descripción breve:** Función física o lógica del componente.
- **Atributos:** Categoría, espacio en inventario, estado de integridad (`INTACTO`, `DEGRADADO`, `DAÑADO`) y ranuras/conexiones.
- **Métodos / Comportamiento:** Aporte y degradación en circuitos, desmontaje/reparación y reporte en `missing_hardware`.

## 3. Minerales (`economia/`)
- **Descripción breve:** Familia y función en el entorno planetario.
- **Atributos:** Familia (`estructural`, `conductor`, `energetico_termico`), ocupación en inventario y variación por sector de riesgo.
- **Métodos / Transformaciones:** Extracción, refinado y consumo en obra, circuitos o fabricación.
