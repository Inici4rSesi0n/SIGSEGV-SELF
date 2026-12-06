# Circuitos y Ensamblaje de Hardware (Simulación Progresiva)

## Principio: Simulación Sencilla de Conexión
- El armado de circuitos se modela de forma simulada y accesible, centrada en conectar piezas de hardware entre sí sin exigir cálculos electrónicos complejos.
- Un circuito base es funcional cuando sus ranuras/módulos requeridos están conectados y su demanda no supera la capacidad disponible del conjunto.

## Escala de Complejidad en Circuitos
- **Nivel Inicial (Fácil / Conexión Directa):** Unir piezas compatibles entre sí (cómputo, memoria, energía, red y actuación). Validación clara de conexiones faltantes o sobrecarga evidente.
- **Nivel Intermedio:** Separación de líneas (energía vs. datos/control), enlaces de respaldo y distribución básica de carga.
- **Nivel Avanzado (Optimización):** Canales dedicados, redundancia de rutas y ajuste fino para mayor rendimiento o tolerancia a fallos, manteniendo la conexión básica siempre funcional.

## Dos Ámbitos de Aplicación
- **Circuito Interno de Unidad / Dispositivo:** Conecta los módulos internos del chasis o equipo y define su capacidad efectiva (memoria, carga y estabilidad).
- **Circuito de Construcción / Fábrica:** Conecta estaciones, nodos, energía y líneas de producción en un sector para operar en conjunto.

## Desgaste por Pieza, Replicación y Fábricas
- Cada pieza conserva su estado individual (`INTACTO`, `DEGRADADO`, `DAÑADO`); una pieza degradada o dañada impacta el rendimiento o continuidad de su conexión en el circuito.
- Al replicar unidades con piezas rescatadas o distintas, el circuito marca los componentes faltantes o degradados (`missing_hardware`).
- Los circuitos funcionales pueden guardarse como plantillas y combinarse con plantillas de software en las fábricas por área para producir unidades en serie.
