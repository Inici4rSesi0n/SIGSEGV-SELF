# Balance: Sectores de Riesgo, Inventario y Desgaste (Fase 4)

## Sectores de Riesgo Planetario
| Sector | Densidad y Calidad de Recursos | Amenaza y Entorno | Valor Típico de OS / Código |
| :--- | :--- | :--- | :--- |
| **Riesgo Bajo** | Alta en básicos y silicio; baja en raros | Mínima; ideal para arranque y pruebas | Básico / alto nivel inicial |
| **Riesgo Intermedio** | Buena presencia de conductores y piezas útiles | Moderada; patrullas y exigencia operativa | Intermedio / perfiles especializados |
| **Riesgo Alto** | Alta riqueza mineral y hardware valioso | Alta; hostiles frecuentes y entorno exigente | Avanzado / alto rendimiento |
| **Riesgo Catastrófico** | Máxima densidad de recursos críticos y OS raros | Extrema; letalidad y condiciones severas | Máximo / bajo nivel y nicho |

## Inventario, Espacio y Desgaste por Pieza
- **Capacidad de inventario:** Jugador (`PID 404`, ampliable vía Buffer I/O), unidades (inspeccionables desde el jugador) y almacenes de sector.
- **Inventario lleno:** Bloquea nuevas recolecciones o transferencias hacia ese contenedor hasta liberar espacio, mover ítems o consumir recursos.
- **Integridad de pieza:** `INTACTO` (operación plena), `DEGRADADO` (rendimiento reducido o mayor carga/calor) y `DAÑADO` (fallo de enlace/función o apto para reparación/desguace).
