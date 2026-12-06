# Ejecución Manual del Jugador (`PID 404 / SELF`)
- `PID 404 / SELF` ejecuta acciones directas sin candados de rol: obra, montaje, cableado, desguace, reparación, recolección y hackeo.
- Con `0` unidades activas, la construcción opera de forma directa bloque a bloque.
- Con `>= 1` unidad activa, se habilitan planos espectrales y delegación respetando los estados de celda (`OPEN_GHOST`, `CLAIMED_BY_UNIT`, `CLAIMED_BY_PLAYER`, `BUILT`).
