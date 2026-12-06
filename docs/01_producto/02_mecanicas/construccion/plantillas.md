# Sistema de Plantillas / Prototipos Reutilizables (Templates)
Cualquier sector o estructura terminada puede seleccionarse para guardarse en la biblioteca del jugador con un nombre personalizado. Al desplegar una plantilla, aplican las mismas validaciones de disponibilidad de unidades por rol.

## Alcance de Guardado (2 niveles)
- `--scope=room`: Extrae y replica únicamente una habitación o sector individual.
- `--scope=structure`: Extrae y replica el complejo completo de habitaciones, muros compartidos y conexiones internas.

## Perfiles de Extracción (4 modos)
- `--structure-only`: Guarda únicamente geometría, muros y puertas (requiere solo BUILD-01 al desplegarse).
- `--with-devices`: Conserva recinto y disposición relativa de hardware sin cableado (requiere BUILD-01 + FAB-01).
- `--full-topology`: Guarda estructura, dispositivos y esquema exacto de enlaces físicos (requiere BUILD-01 + FAB-01 + PATCH-BOT).
- `--layout-only`: Extrae únicamente el acomodo de equipos y enlaces para aplicarlo dentro de otra habitación compatible ya construida (requiere FAB-01 + PATCH-BOT).
