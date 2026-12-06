# Ciclo de Recolección, Almacenamiento y Uso de Recursos

## Obtención y Recolección
- El jugador obtiene minerales y piezas mediante extracción manual directa, unidades/estaciones recolectoras (`SCRAP-D`), desmontaje o extracción tras inhabilitar enemigos (`DISABLED`).
- La densidad y riqueza de recursos escalan con el peligro del sector planetario (*Riesgo Bajo*, *Riesgo Intermedio*, *Riesgo Alto*, *Riesgo Catastrófico*).

## Límite de Espacio y Saturación de Inventario
- Cada ítem consume espacio en el inventario del jugador, en unidades (inspeccionables) o en almacenes/edificios.
- Si el espacio es insuficiente, se impide o limita la recogida hasta liberar espacio, transferir a un almacén o consumir recursos.

## Uso, Refinado y Mantenimiento
- Los minerales y piezas se consumen al colocar bloques, tender enlaces, conectar circuitos o fabricar/replicar unidades.
- Las piezas `DEGRADADAS` o `DAÑADAS` pueden repararse o desmontarse para recuperar parte del material o componentes, aplicando el desgaste correspondiente.
- Los faltantes al armar o replicar quedan reflejados en el diagnóstico y en `missing_hardware`.
