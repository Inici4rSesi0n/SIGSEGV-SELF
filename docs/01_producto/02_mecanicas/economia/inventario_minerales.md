# Inventario con Límite de Espacio y Minerales

## Inventario con Límite de Espacio
- Los minerales y las piezas de hardware se almacenan en un inventario con capacidad limitada (espacio / slots / carga).
- El atributo **Capacidad de Carga / Buffer I/O** de `PID 404` incrementa el espacio disponible del jugador; los almacenes o estaciones amplían la capacidad local.
- Si el inventario está lleno, se bloquea o limita la recogida o transferencia hasta liberar espacio, enviar a un almacén o consumir recursos.

## Familias de Minerales
- **Estructurales / Obra Civil:** Insumos base para muros, suelos, carcasas y estructuras (ej. silicio en bruto, roca/escoria, aleaciones base).
- **Conductores / Electrónicos:** Insumos para cableado, buses, placas y sensores (ej. cobre, metales conductores, semiconductores).
- **Energéticos / Térmicos:** Insumos para refrigeración, disipación y soporte energético.
