# Estructuras, Almacenes y Fábricas por Área

## Salas, Muros y Puertas
- Definen recintos físicos, estabilidad térmica, cableado estructurado y seguridad física en la capa de Realidad.

## Infraestructura Operativa y Producción
- **Almacén / Buffer de Sector:** Amplía la capacidad local para minerales y piezas de hardware con límite de espacio.
- **Estación de Refinado y Mantenimiento:** Procesa minerales base, repara o desmonta piezas (`INTACTO`, `DEGRADADO`, `DAÑADO`) y gestiona desgaste.
- **Fábrica por Área:** Combina esquema de circuito + plantilla de software + insumos disponibles para producir o reponer unidades de forma automatizada, reportando `missing_hardware` si faltan componentes.
