# Modelo Base de Stats, Inventario y Skills Emergentes

## Herencia Base Compartida (Jugador y Unidades)
Tanto `PID 404 / SELF` como las unidades heredan una misma estructura base para evitar duplicación:
- **Stats Mejorables por Nivel (Estilo ARK):** Al subir de nivel, se obtienen puntos para asignar manualmente a:
  - *Ejecución / CPU:* Velocidad de acción, ensamblaje o procesamiento.
  - *Carga / Buffer I/O:* Capacidad de transporte y espacio de inventario/buffer.
  - *Estabilidad Térmica:* Resistencia a calor, sobrecarga y entornos hostiles.
  - *Concurrencia / Ancho de Banda:* Capacidad de coordinación, enlace y alternancia de tareas.
- **Inventario Inspeccionable:** Espacio limitado para minerales y piezas de hardware (`INTACTO`, `DEGRADADO`, `DAÑADO`). El jugador puede consultar el inventario de cada unidad y mover ítems o administrar su uso.

## Skills Emergentes por Actividad
- En las unidades, las skills aparecen de forma dinámica cuando ejecutan una actividad (construcción, extracción, reparación, transporte, enlace o ensamblaje) y progresan conforme repiten la tarea.
- Complementan los puntos de stat por nivel y los Años de Servicio (`experiencia_mentoria.md`) sin sustituir los límites del circuito ni la memoria/RAM.
