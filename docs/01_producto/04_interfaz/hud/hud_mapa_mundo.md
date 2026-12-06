# HUD Principal y Vista Planetaria

## Indicadores Globales
- **Contexto de sector:** Muestra el nivel de riesgo actual (Riesgo Bajo, Riesgo Intermedio, Riesgo Alto, Riesgo Catastrófico) y alertas ambientales o de amenaza.
- **Estado de `PID 404 / SELF`:** Nivel, puntos de stat disponibles, ocupación de inventario y estado térmico/carga.
- **Alertas críticas en tiempo real:** Temporizador activo de enemigos en estado `DISABLED`, advertencias de inventario lleno y avisos de saturación en unidades.

## Modos de Construcción en Mapa
- **Ejecución directa (`0` unidades):** Marcador de colocación bloque a bloque y consulta rápida de materiales requeridos.
- **Planos espectrales (`>= 1` unidad):** Superposición visual de celdas con estados `OPEN_GHOST`, `CLAIMED_BY_UNIT`, `CLAIMED_BY_PLAYER` y `BUILT` para coordinar obra sin colisiones.
