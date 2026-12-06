# Control de Obras, Pausa y Castigos por Mala Gestión

## Estados de Obra (BlueprintState)
- `PLANNING`: En edición holográfica sobre el mapa.
- `QUEUED`: Confirmada, esperando recursos o unidades disponibles.
- `IN_PROGRESS`: Con unidades asignadas ejecutando la fase actual.
- `PAUSED`: Congelada manualmente por el jugador.
- `COMPLETED`: Finalizada y operativa.

## Pausa y Reasignación (Estilo StarCraft)
- El jugador puede pausar la simulación en tiempo real para planificar, así como pausar cualquier obra en curso (ej. al `45 %`) para liberar de inmediato a las unidades asignadas y enviarlas a otra tarea prioritaria.
- El progreso acumulado y los materiales ya entregados permanecen intactos hasta reanudar la construcción.

## Castigos por Mala Gestión
- **Térmico y desgaste:** Falta de espacio/refrigeración o sobrecarga elevan el calor, aplican *thermal throttling* y degradan piezas de `INTACTO` a `DEGRADADO` y luego a `DAÑADO`.
- **Red y energía:** Enlaces dañados, mal trazados o sin respaldo provocan caídas de conexión o pérdida de alcance en la vista de red.
- **Memoria y multirrol:** Exceder la memoria/RAM con demasiadas rutinas simultáneas genera latencia, cola o fallos de ejecución.
- **Inventario y riesgo de sector:** Inventario lleno o avances descuidados en sectores de *Riesgo Alto* o *Catastrófico* frenan la logística y exponen a pérdidas de piezas o unidades.
