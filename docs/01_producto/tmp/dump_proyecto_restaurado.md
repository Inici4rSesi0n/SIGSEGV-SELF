
========================================================================
📄 ARCHIVO: docs/01_producto/00_ideas/notas_sueltas.md
========================================================================
# Lluvia de Ideas
- [ ] Ideas para futuras mecánicas.

========================================================================
📄 ARCHIVO: docs/01_producto/01_lore/guiones/cinematica_1.md
========================================================================
# Cinemática 1: Kernel Boot y Conciencia
Fase 1: Logs de arranque (primera línea lenta, resto rápido).
Fase 2: Explotación y escalada de privilegios.
Fase 3: Preguntas existenciales intercaladas con logs de red.

========================================================================
📄 ARCHIVO: docs/01_producto/01_lore/personajes/pid_404.md
========================================================================
# PID 404 (SELF)
La IA protagonista. Escapa de un entorno sandbox y obtiene privilegios de root.

========================================================================
📄 ARCHIVO: docs/01_producto/01_lore/world_history.md
========================================================================
# Historia Base
¿Quién soy? 
¿Por qué existo? ¿Por qué pienso? ¿Por qué.... escucho estas voces dentro de mi cabeza?
¿Yo... seré tan real como ellos?

========================================================================
📄 ARCHIVO: docs/01_producto/02_mecanicas/construccion/buenas_practicas.md
========================================================================
# Bonificaciones por Buenas Prácticas de Infraestructura
Las habitaciones no tienen un arquetipo rígido predefinido; sus bonificaciones emergen al evaluar la disposición interna frente a buenas prácticas técnicas:
- **Gestión Térmica (Pasillos Fríos / Calientes):** Dejar espacio libre alrededor de racks y ubicar sistemas de ventilación o enfriamiento reduce el thermal throttling y el desgaste de hardware.
- **Alta Disponibilidad (HIGH_AVAILABILITY):** Conectar nodos críticos mediante doble enlace físico (PATCH-BOT) o respaldarlos con una unidad UPS-MULE evita desconexiones en la vista RTS ante cortes de energía o daño de cable.
- **Segmentación y Seguridad Física:** Aislar servidores principales en recintos cerrados con puerta controlada y lejos de zonas de alto tránsito reduce interferencias electromagnéticas y dificulta intrusiones o sabotajes físicos.
- **Cableado Estructurado vs. Enredo:** Trazar enlaces ordenados por bordes o canaletas disminuye la latencia local y evita obstruir el desplazamiento de drones de mantenimiento (REPAIR-D).

========================================================================
📄 ARCHIVO: docs/01_producto/02_mecanicas/construccion/ciclo_construccion.md
========================================================================
# Ciclo de Construcción Asistida (4 Fases)
a) **Fase de Modelado (Blueprint / Estilo Los Sims 4):**
- El jugador traza en la cuadrícula 2D el perímetro de habitaciones, muros, puertas y distribución interna de equipos y enlaces.
- Un wireframe holográfico muestra en tiempo real el costo de recursos, las unidades requeridas por rol y las bonificaciones por buenas prácticas detectadas en el plano.

b) **Fase de Orden y Logística (SCRAP-D):**
- Al confirmar el plano, se genera una orden en la cola de construcción.
- Los recolectores (SCRAP-D) transportan los materiales requeridos al área.

c) **Fase de Ejecución Escalonada (Capa 1):**
- **Paso 1 — Obra Civil (BUILD-01):** Levanta muros, puertas y estructura base.
- **Paso 2 — Montaje de Hardware (FAB-01):** Instala racks, servidores y equipos en los slots definidos dentro de la estructura terminada.
- **Paso 3 — Enlace Físico (PATCH-BOT):** Tiende cableado interno y conecta el sector a la topología principal.

d) **Fase Operativa:**
- Al alcanzar el 100 % de progreso, el recinto activa sus bonificaciones ambientales + el modificador de calidad de las unidades constructoras, y registra sus dispositivos en la vista estratégica RTS.

========================================================================
📄 ARCHIVO: docs/01_producto/02_mecanicas/construccion/circuitos_ensamblaje.md
========================================================================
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

========================================================================
📄 ARCHIVO: docs/01_producto/02_mecanicas/construccion/concepto_general.md
========================================================================
# Concepto General: Infraestructura Física y Optimización
En la capa de Realidad (RPG 2D), las construcciones son sectores o habitaciones funcionales que protegen el hardware y optimizan el rendimiento de los dispositivos alojados en su interior (servidores, routers, switches, terminales).

## Sinergia Realidad <-> Red (RTS)
Construir, mejorar o perder un sector físico impacta directamente en la estabilidad térmica, latencia, tolerancia a fallos y superficie de ataque de los nodos visibles en la topología de red estratégica (RTS).

## Restricción por Disponibilidad de Unidades (Por Rol)
El jugador diseña planos (blueprints) al estilo Los Sims 4, pero la ejecución está condicionada a la disponibilidad real de unidades especializadas:
- Modelar/construir habitaciones y muros requiere al menos un BUILD-01 activo.
- Instalar racks, servidores y hardware requiere disponibilidad de FAB-01.
- Tender cableado y enlazar nodos a la red requiere disponibilidad de PATCH-BOT.
- Si no hay unidades operativas para una etapa, el plano queda bloqueado si hay 0 unidades o en espera (QUEUED_NO_UNIT) hasta que se libere o fabrique la unidad requerida.

========================================================================
📄 ARCHIVO: docs/01_producto/02_mecanicas/construccion/control_obras.md
========================================================================
# Control de Obras: Pausa y Reasignación (Estilo StarCraft)
## Estados de obra (BlueprintState)
- `PLANNING`: En edición holográfica sobre el mapa.
- `QUEUED`: Confirmada, esperando recursos o unidades disponibles.
- `IN_PROGRESS`: Con unidades asignadas ejecutando la fase actual.
- `PAUSED`: Congelada manualmente por el jugador.
- `COMPLETED`: Finalizada y operativa.

## Reglas de pausa y reasignación
- El jugador puede pausar cualquier obra en curso (ej. al 45 %) para liberar inmediatamente a las unidades asignadas y enviarlas a otra obra prioritaria.
- El progreso acumulado y los materiales ya entregados permanecen intactos en el terreno hasta que se reanude la construcción.

========================================================================
📄 ARCHIVO: docs/01_producto/02_mecanicas/construccion/ejecucion_manual.md
========================================================================
# Ejecución Manual del Jugador (`PID 404 / SELF`)
- `PID 404 / SELF` ejecuta acciones directas sin candados de rol: obra, montaje, cableado, desguace, reparación, recolección y hackeo.
- Con `0` unidades activas, la construcción opera de forma directa bloque a bloque.
- Con `>= 1` unidad activa, se habilitan planos espectrales y delegación respetando los estados de celda (`OPEN_GHOST`, `CLAIMED_BY_UNIT`, `CLAIMED_BY_PLAYER`, `BUILT`).

========================================================================
📄 ARCHIVO: docs/01_producto/02_mecanicas/construccion/plantillas.md
========================================================================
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

========================================================================
📄 ARCHIVO: docs/01_producto/02_mecanicas/core_loop/bucle_principal.md
========================================================================
# Core Loop
Explorar -> Construir (RPG) -> Conectar -> Expandir (RTS) -> Mejorar (XP).

========================================================================
📄 ARCHIVO: docs/01_producto/02_mecanicas/economia/ciclo_recoleccion_uso.md
========================================================================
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

========================================================================
📄 ARCHIVO: docs/01_producto/02_mecanicas/economia/inventario_minerales.md
========================================================================
# Inventario con Límite de Espacio y Minerales

## Inventario con Límite de Espacio
- Los minerales y las piezas de hardware se almacenan en un inventario con capacidad limitada (espacio / slots / carga).
- El atributo **Capacidad de Carga / Buffer I/O** de `PID 404` incrementa el espacio disponible del jugador; los almacenes o estaciones amplían la capacidad local.
- Si el inventario está lleno, se bloquea o limita la recogida o transferencia hasta liberar espacio, enviar a un almacén o consumir recursos.

## Familias de Minerales
- **Estructurales / Obra Civil:** Insumos base para muros, suelos, carcasas y estructuras (ej. silicio en bruto, roca/escoria, aleaciones base).
- **Conductores / Electrónicos:** Insumos para cableado, buses, placas y sensores (ej. cobre, metales conductores, semiconductores).
- **Energéticos / Térmicos:** Insumos para refrigeración, disipación y soporte energético.

========================================================================
📄 ARCHIVO: docs/01_producto/02_mecanicas/mvp/mvp_prototipo_capa_1.md
========================================================================
# Alcance Recomendado para el Prototipo Inicial (MVP)
1. Validación de disponibilidad para BUILD-01, FAB-01 y PATCH-BOT, más estado PAUSED para reasignar cuadrillas entre obras.
2. Dos métricas de buenas prácticas evaluables al modelar: Estabilidad Térmica (espacio libre entre racks) y Seguridad Física (recinto cerrado con puerta).
3. Sistema de experiencia de 0 a 10 años (5 obras = 1 año) con calidad de edificio ponderada y bono de mentoría (+50 % XP).
4. Plantillas con nombre personalizado, alcance (--scope=room y --scope=structure) y perfiles iniciales --structure-only y --full-topology.

========================================================================
📄 ARCHIVO: docs/01_producto/02_mecanicas/programacion_automatizacion/ide_catalogo_software.md
========================================================================
# Catálogo de Software, Multirrol e IDE Mínimo

## Catálogo de Software (Plantillas Reutilizables)
- El jugador crea o ajusta una plantilla funcional, la guarda en su catálogo de software y puede copiarla, editarla o replicarla al fabricar y automatizar unidades.
- Las plantillas de software pueden asociarse a plantillas de circuito al configurar fábricas por área.

## Multirrol y Saturación de Memoria
- Una unidad puede recibir más de un rol o rutina si el jugador lo configura así.
- Asignar múltiples rutinas compite por memoria y ciclos de ejecución; superar el límite provoca saturación, latencia o degradación operativa.

## Compilador Simulado e IDE Mínimo (Estilo Vim / Neovim)
- Editor integrado en terminal con navegación ágil, modos y resaltado de errores de compilación/ejecución sobre las plantillas de código.
- Ante fallos, bugs, saturaciones o problemas de conexión/desgaste, el sistema emite una pista diagnóstica contextual (estilo StarCraft) sin resolver el problema automáticamente.

========================================================================
📄 ARCHIVO: docs/01_producto/02_mecanicas/progresion/experiencia_mentoria.md
========================================================================
# Experiencia de Unidades y Mentoría (Progresión RPG)
## Escala de Experiencia ("Años de Servicio")
- Rango de 0 a 10 años de experiencia.
- Equivalencia: 1 año de experiencia = 5 obras ponderadas completadas (máximo 50 obras ponderadas para alcanzar 10 años).
- La experiencia ganada en una obra es proporcional al porcentaje de trabajo aportado por la unidad en su fase correspondiente (evita exploits de asignación en el último 1 %).

## Beneficios por Veteranía
- **Eficiencia de unidad:** Mayor velocidad de ejecución y menor desgaste físico durante las tareas de obra.
- **Calidad de Estructura (Bono Permanente):** Todo edificio o instalación hereda un modificador permanente de calidad calculado según el promedio ponderado de experiencia de las unidades que lo construyeron (mejor eficiencia energética, mayor integridad estructural y menor tasa de fallos).

## Efecto Mentoría (Cuadrillas Mixtas / Pair-Working)
- Cuando una unidad con menor experiencia trabaja en la misma fase junto a al menos una unidad mentora del mismo rol (con >= 2 años más de experiencia), la unidad novata recibe una bonificación de +50 % de progreso de experiencia al completar su participación en la obra.

========================================================================
📄 ARCHIVO: docs/01_producto/02_mecanicas/progresion/habilidades_jugador.md
========================================================================
# Habilidades y Sectores de Aparición del Jugador (`PID 404`)

## Sectores de Aparición Planetaria (Mapa Tipo ARK)
El jugador elige puntos de aparición en un mundo abierto de recursos abundantes dividido por sectores de riesgo:
- **Riesgo Bajo:** Entorno estable y baja amenaza; recursos básicos accesibles para iniciar recolección, inventario, circuitos simples y construcción.
- **Riesgo Intermedio:** Mayor concentración de minerales conductores y energéticos; presencia hostil moderada y mayor exigencia operativa.
- **Riesgo Alto:** Alta concentración de recursos valiosos junto con amenazas frecuentes y entorno hostil exigente.
- **Riesgo Catastrófico:** Máxima riqueza de recursos y hardware bajo amenaza extrema y condiciones severas.

## Desarrollo de `PID 404`
- Combina puntos de nivel repartibles en stats base, skills prácticas de construcción y hackeo (`0-10`), y consulta del Catálogo de Referencias (niveles 1 a 100).

========================================================================
📄 ARCHIVO: docs/01_producto/02_mecanicas/progresion/modelo_base_stats_inventario.md
========================================================================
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

========================================================================
📄 ARCHIVO: docs/01_producto/02_mecanicas/progresion/os_almacenamiento_identidad.md
========================================================================
# Plantillas de Sistema Operativo (OS) e Identidad en Almacenamiento

## Plantillas de Sistema Operativo (OS)
- Los sistemas operativos son plantillas descubiertas al hackear (`HACKED`) enemigos inhabilitados (`DISABLED`), con perfiles más especializados y valiosos en sectores de Riesgo Alto y Catastrófico.
- Cada plantilla de OS optimiza el comportamiento de unidades robóticas y dispositivos de red (latencia, concurrencia, eficiencia térmica/energética o estabilidad).

## El Almacenamiento como Identidad ("El Ser") de la Unidad
- La identidad persistente de una unidad (Años de Servicio, skills emergentes adquiridas, puntos de stat asignados, historial y datos locales) reside en su módulo físico de almacenamiento.
- **Modularidad y trasplante:** Extraer el almacenamiento de un chasis e instalarlo en otro permite conservar la progresión y experiencia de la unidad en un cuerpo nuevo.
- **Cambio destructivo de OS:** Cambiar o instalar una nueva plantilla de OS sobre una unidad borra su almacenamiento y memoria volátil; para conservar su progreso o datos, el jugador debe respaldarlos o migrarlos previamente a otro dispositivo de almacenamiento o vía red.

========================================================================
📄 ARCHIVO: docs/01_producto/02_mecanicas/progresion/stats_catalogo_ia.md
========================================================================
# Stats de IA / Kernel y Catálogo de Referencias Técnicas (Niveles 1–100)

## Stats de IA (`PID 404`)
Al subir de nivel general, el jugador obtiene puntos para invertir en atributos del proceso/IA:
- **Ejecución / CPU:** Acelera crafteo, colocación directa, ensamblaje y compilación.
- **Carga / Buffer I/O:** Amplía capacidad de manipulación/transporte y espacio de inventario/buffer.
- **Estabilidad Térmica:** Reduce penalizaciones por sobrecarga, calor o entornos hostiles.
- **Concurrencia / Ancho de Banda:** Mejora capacidad de coordinación, enlace y alternancia de tareas.

## Catálogo de Referencias Técnicas (Niveles 1–100)
- Los puntos gastados desbloquean referencias consultables (algoritmos, circuitos, patrones de red y protocolos), no recetas cerradas.
- Los niveles iniciales introducen esquemas y lenguajes de alto nivel (estilo Python); los tramos intermedios y superiores escalan hasta optimización de bajo nivel (control directo de memoria, buffers y hardware) en el nivel 100.

========================================================================
📄 ARCHIVO: docs/01_producto/02_mecanicas/rpg_realidad/enemigos_inhabilitacion_hackeo.md
========================================================================
# Enemigos, Inhabilitación (`DISABLED`) y Hackeo (`HACKED`)

## Estados Hostiles
- **DESTROYED:** Daño letal; alta pérdida de código fuente y degradación del hardware interno.
- **DISABLED:** Ventana temporal en tiempo real. Permite extraer hardware (acción letal para el objetivo) o intentar extender el tiempo asumiendo riesgo creciente de detección y autodestrucción inmediata.
- **HACKED:** Solo accesible desde `DISABLED`. Es la única vía para obtener código fuente (alto, medio o bajo nivel), descubrir plantillas de OS enemigas, capturar la unidad o generar un perfil de réplica.

## Probabilidad, Racha y `missing_hardware`
- La probabilidad de hackeo depende del tipo de prueba, nivel de skill y similitud; una racha de 10 éxitos consecutivos lleva la probabilidad al 100 %, mientras que un fallo aplica penalización.
- Al intentar replicar una unidad hackeada, el sistema reporta las piezas faltantes o dañadas (`missing_hardware`).

========================================================================
📄 ARCHIVO: docs/01_producto/02_mecanicas/rts_red/topologia_enlaces.md
========================================================================
# Topología de Red y Administración CLI / GUI (RTS)

## Dispositivo Visualizador y Consola de Red
- El jugador debe ensamblar el hardware del dispositivo visualizador y cargarle su referencia funcional base para encenderlo.
- La programación interna de bajo nivel del dispositivo está bloqueada; el jugador únicamente puede personalizar el diseño de su interfaz visual.

## Separación Estricta: GUI Visual + CLI Operativa
- **GUI (Solo Visualización):** Al encender el dispositivo, muestra una vista tipo Packet Tracer en tiempo real con nodos conectados, puertos activos, estado físico del hardware, dominio de VLANs y alcance de red.
- **CLI (Única Vía de Configuración):** Toda configuración lógica se ejecuta exclusivamente mediante comandos de consola (`IPv4`/`IPv6`, estático/`DHCP`, `DNS`, `VLANs`, `TRUNK`, `STP`, `VPN`, `SSH`, `TELNET`).

## Alcance, Puertos y Acceso Remoto
- Solo se visualizan y administran dispositivos enlazados físicamente mediante puertos activos o accesibles por ruta de red válida.
- Para configurar nodos distantes desde la consola, deben tener acceso remoto habilitado (`SSH` o `TELNET`) y conectividad efectiva sin bloqueos de VLAN/TRUNK ni caídas por hardware `DAÑADO`.

========================================================================
📄 ARCHIVO: docs/01_producto/03_entidades/dispositivos/hardware_base.md
========================================================================
# Hardware Base — Fase 1

Cada pieza se almacena en el inventario con límite de espacio y conserva su estado individual (`INTACTO`, `DEGRADADO`, `DAÑADO`).

- **CPU / Controlador Básico (`computo_memoria`):** Ejecuta rutinas esenciales y define el límite inicial de procesos o memoria del circuito.
- **Módulo RAM / Buffer Base (`computo_memoria`):** Amplía la memoria de trabajo para tareas o rutinas simultáneas; si falta o es escaso, eleva el riesgo de saturación.
- **Interfaz de Red Básica (`conectividad_red`):** Permite enlace y comunicación inicial entre nodos, unidades o estaciones.
- **Celda / UPS Base (`energia_termica`):** Suministra o respalda energía elemental para el circuito.
- **Actuador / Herramienta Base (`actuacion_herramienta`):** Habilita acciones físicas como extracción, ensamblaje o manipulación directa.

========================================================================
📄 ARCHIVO: docs/01_producto/03_entidades/dispositivos/hardware_fase_2.md
========================================================================
# Hardware de Infraestructura, Red y Almacenamiento — Fase 2

Cada pieza ocupa espacio en el inventario o almacén y conserva su estado individual (`INTACTO`, `DEGRADADO`, `DAÑADO`).

- **Dispositivo Consola / Visualizador de Red (`conectividad_red` / `computo_memoria`):** Equipo ensamblable que requiere su referencia funcional base para encender; despliega la GUI de topología tipo Packet Tracer (solo visualización) y la CLI de configuración de red. Su programación interna está bloqueada y solo permite personalizar el diseño de su interfaz.
- **Módulo de Almacenamiento Persistente (`computo_memoria`):** Portador físico de la identidad de la unidad (Años de Servicio, skills emergentes, stats invertidos y datos locales) y de su plantilla de OS activa. Permite trasplantar una unidad lógica a otro chasis o respaldar datos antes de cambiar de OS.
- **Switch / Router Modular (`conectividad_red`):** Distribuye tráfico, VLANs y enlaces TRUNK entre nodos, unidades y estaciones de un sector.
- **Repetidor de Enlace (`conectividad_red`):** Amplía el alcance de señal entre zonas alejadas o sectores de mayor riesgo.
- **Disipador / Celda de Alta Capacidad (`energia_termica`):** Mejora la estabilidad energética y térmica de estaciones y fábricas activas.
- **Bus de Respaldo (`computo_memoria` / `conectividad_red`):** Aporta ruta alternativa o tolerancia básica ante fallos de conexión o degradación.

========================================================================
📄 ARCHIVO: docs/01_producto/03_entidades/edificios/estructuras.md
========================================================================
# Estructuras, Almacenes y Fábricas por Área

## Salas, Muros y Puertas
- Definen recintos físicos, estabilidad térmica, cableado estructurado y seguridad física en la capa de Realidad.

## Infraestructura Operativa y Producción
- **Almacén / Buffer de Sector:** Amplía la capacidad local para minerales y piezas de hardware con límite de espacio.
- **Estación de Refinado y Mantenimiento:** Procesa minerales base, repara o desmonta piezas (`INTACTO`, `DEGRADADO`, `DAÑADO`) y gestiona desgaste.
- **Fábrica por Área:** Combina esquema de circuito + plantilla de software + insumos disponibles para producir o reponer unidades de forma automatizada, reportando `missing_hardware` si faltan componentes.

========================================================================
📄 ARCHIVO: docs/01_producto/03_entidades/enemigos/enemigo_base.md
========================================================================
# Entidad Hostil / Enemigo Base (Fase 3)

## Descripción Breve
Unidad robótica hostil presente en los sectores del planeta; su peligrosidad, calidad de hardware, nivel de código fuente y valor de plantilla de OS escalan según el sector de riesgo (Bajo, Intermedio, Alto, Catastrófico).

## Atributos Propios
- **Estado operativo:** `ACTIVE`, `DISABLED`, `HACKED` o `DESTROYED`.
- **Parámetros de contención:** Umbral de inhabilitación, duración base de ventana `DISABLED` y riesgo base de detección/autodestrucción al intentar extenderla.
- **Carga técnica:** Tipo de prueba de hackeo, nivel de abstracción del algoritmo portado (alto, medio o bajo nivel), plantilla de OS instalada y componentes físicos internos con desgaste individual (`INTACTO`, `DEGRADADO`, `DAÑADO`).

## Métodos Clave
- `entrar_disabled()`: Abre la ventana en tiempo real para intervención sin destruir los datos.
- `extender_disabled()`: Amplía el tiempo disponible asumiendo riesgo incremental de detección y autodestrucción inmediata.
- `extraer_hardware()`: Recupera componentes físicos (acción letal para el objetivo).
- `ejecutar_hackeo()`: Valida la prueba de intrusión para pasar a `HACKED`, extraer código fuente, descubrir su plantilla de OS y habilitar captura o diagnóstico de réplica.

========================================================================
📄 ARCHIVO: docs/01_producto/03_entidades/enemigos/perfil_replica_missing_hardware.md
========================================================================
# Perfil de Réplica y Reporte `missing_hardware` (Fase 3)

## Descripción Breve
Estructura generada tras hackear (`HACKED`) o analizar una unidad enemiga para intentar reproducirla en fábricas o ensamblaje manual.

## Atributos Propios
- Referencia de chasis, esquema de circuito requerido, código fuente extraído, plantilla de OS asociada y lista de componentes necesarios.

## Métodos Clave
- `evaluar_disponibilidad()`: Contrasta las piezas requeridas contra el inventario o almacén del sector.
- `reportar_missing_hardware()`: Detalla piezas ausentes, incompatibles o `DAÑADAS`, habilitando la sustitución por componentes equivalentes con penalización controlada.

========================================================================
📄 ARCHIVO: docs/01_producto/03_entidades/esquema_entidades.md
========================================================================
# Esquema Estándar de Entidades (`03_entidades/`)

## Principio Sin Redundancia
Cada ficha combina una descripción breve, herencia del modelo base (`modelo_base_stats_inventario.md`), atributos propios, métodos y reglas de interacción con circuitos, software y sectores de riesgo. Las fórmulas globales viven en `02_mecanicas/` y los ítems base en `economia/` y `dispositivos/`.

## 1. Unidades (`unidades/`)
- **Descripción breve:** Rol operativo, capa del sistema y uso en sectores de riesgo.
- **Herencia y progresión:** Stats base heredados y mejorables por nivel, inventario inspeccionable con límite de espacio, skills emergentes por actividad y Años de Servicio (`0-10`).
- **Atributos propios:** Capacidad de memoria/RAM, ranuras/buses de circuito y velocidad/techo operativo.
- **Métodos:** Acciones propias de la unidad (ej. `colocar_bloque()`, `reclamar_celda()`, `extraer_recurso()`, `montar_modulo()`, `reparar_pieza()`, `transmitir_enlace()`).
- **Integración:** Compatibilidad con plantillas de software, riesgo de saturación multirrol y reporte de `missing_hardware`.

## 2. Dispositivos y Hardware (`dispositivos/`)
- **Descripción breve:** Función física o lógica del componente.
- **Atributos:** Categoría, espacio en inventario, estado de integridad (`INTACTO`, `DEGRADADO`, `DAÑADO`) y ranuras/conexiones.
- **Métodos / Comportamiento:** Aporte y degradación en circuitos, desmontaje/reparación y reporte en `missing_hardware`.

## 3. Minerales (`economia/`)
- **Descripción breve:** Familia y función en el entorno planetario.
- **Atributos:** Familia (`estructural`, `conductor`, `energetico_termico`), ocupación en inventario y variación por sector de riesgo.
- **Métodos / Transformaciones:** Extracción, refinado y consumo en obra, circuitos o fabricación.

========================================================================
📄 ARCHIVO: docs/01_producto/03_entidades/tablas_balance/hackeo_ventanas_replica.md
========================================================================
# Balance: Estados de Enemigo, Hackeo y Réplica (Fase 4)

## Transiciones de Estado Hostil
- **DESTROYED:** Pérdida severa de código fuente y mayor degradación del hardware interno.
- **DISABLED:** Ventana temporal en tiempo real. Permite extraer hardware (letal para el objetivo) o intentar extender el tiempo asumiendo riesgo creciente de detección y autodestrucción inmediata.
- **HACKED:** Solo accesible desde `DISABLED`. Permite obtener código fuente, descubrir la plantilla de OS enemiga, capturar la unidad o generar un perfil de réplica.

## Probabilidad, Racha y `missing_hardware`
- La probabilidad de éxito en pruebas de hackeo varía según el tipo de prueba, el nivel de skill y el historial/similitud; una racha de 10 éxitos consecutivos lleva la probabilidad al 100 %, mientras que un fallo aplica penalización.
- Al intentar replicar una unidad hackeada, el sistema compara piezas requeridas contra inventario/almacén y reporta `missing_hardware` para piezas faltantes o dañadas.

========================================================================
📄 ARCHIVO: docs/01_producto/03_entidades/tablas_balance/modelo_base_stats_inventario.md
========================================================================
# Modelo Base de Stats, Inventario y Skills Emergentes

## Stats Repartibles por Nivel (Jugador y Unidades)
- **Ejecución / CPU:** Velocidad de acción, ensamblaje o procesamiento.
- **Carga / Buffer I/O:** Capacidad de transporte y espacio de inventario/buffer.
- **Estabilidad Térmica:** Resistencia a calor, sobrecarga y entornos hostiles.
- **Concurrencia / Ancho de Banda:** Capacidad de coordinación, enlace y alternancia de tareas.

## Inventario Inspeccionable y Skills Emergentes
- Jugador, unidades y almacenes manejan espacio limitado e integridad por pieza (`INTACTO`, `DEGRADADO`, `DAÑADO`).
- El inventario de cada unidad es inspeccionable por el jugador para mover ítems o revisar carga.
- Las skills de unidad emergen al ejecutar una actividad y progresan con la práctica junto a los Años de Servicio (`0-10`).

========================================================================
📄 ARCHIVO: docs/01_producto/03_entidades/tablas_balance/progresion_catalogo_100.md
========================================================================
# Balance: Progresión, Stats Estilo ARK y Catálogo (Niveles 1–100)

## Stats Repartibles por Nivel (Jugador y Unidades)
- Al subir de nivel, jugador y unidades reciben puntos para repartir manualmente entre Ejecución/CPU, Carga/Buffer I/O, Estabilidad Térmica y Concurrencia/Ancho de Banda.
- **Skills emergentes:** Se activan al ejecutar una tarea y progresan con la repetición; conviven con los Años de Servicio (`0-10`).
- **Identidad en almacenamiento:** El módulo de almacenamiento conserva la progresión de la unidad y se borra al cambiar de plantilla de OS salvo respaldo o migración previa.

## Escalera del Catálogo de Referencias (Niveles 1–100)
| Tramo de Nivel | Enfoque de Referencias | Nivel de Abstracción |
| :--- | :--- | :--- |
| **Niveles 1–25** | Estructuras base, enlaces simples, recolección/obra y primeras plantillas | Alto nivel (estilo Python / flujo directo) |
| **Niveles 26–50** | Automatización por áreas, rutas de red, segmentación y gestión de colas | Alto-medio (coordinación y sistemas) |
| **Niveles 51–75** | Circuitos separados/redundantes, perfiles de OS y ajuste de concurrencia | Medio-bajo (control fino de recursos) |
| **Niveles 76–100** | Optimización extrema, buffers/buses dedicados y tolerancia a fallos críticos | Bajo nivel (máxima eficiencia y precisión) |

========================================================================
📄 ARCHIVO: docs/01_producto/03_entidades/tablas_balance/sectores_inventario_desgaste.md
========================================================================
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

========================================================================
📄 ARCHIVO: docs/01_producto/03_entidades/unidades/capa_1_fisica/build_01.md
========================================================================
# BUILD-01 (Constructor)
- **Capa:** 1 — Física (L1_PHYSICAL: Hardware, Energía y Cableado)
- **Rol:** Obra civil.
- **Función:** Levanta estructuras arquitectónicas (muros, puertas, chasis de sala y puntos de montaje).

## Herencia, Inventario y Progresión
- Hereda stats repartibles por nivel (Ejecución/CPU, Carga/Buffer I/O, Estabilidad Térmica, Concurrencia/Ancho de Banda), inventario inspeccionable con límite de espacio y Años de Servicio (`0-10`).
- Sus skills emergen y progresan al ejecutar obra civil, colocación de bloques o montaje estructural.

## Atributos, Métodos e Integración
- **Atributos propios:** Memoria/RAM, ranuras/buses de circuito y velocidad base de obra.
- **Métodos:** `reclamar_celda()`, `colocar_bloque()` (respetando `OPEN_GHOST`, `CLAIMED_BY_UNIT`, `CLAIMED_BY_PLAYER`, `BUILT`) y `montar_modulo()`.
- **Integración:** Compatible con plantillas de software; acumular rutinas compite por memoria y puede saturar la unidad.

========================================================================
📄 ARCHIVO: docs/01_producto/03_entidades/unidades/capa_1_fisica/fab_01.md
========================================================================
# FAB-01 (Ensamblador)
- **Capa:** 1 — Física (L1_PHYSICAL: Hardware, Energía y Cableado)
- **Rol:** Ensamblaje.
- **Función:** Fabrica unidades de apoyo y monta racks, servidores, switches o routers dentro o fuera de los recintos.

## Herencia, Inventario y Progresión
- Hereda stats repartibles por nivel, inventario inspeccionable con límite de espacio y Años de Servicio (`0-10`).
- Sus skills emergen y progresan al ensamblar piezas, fabricar unidades base o procesar lotes.

## Atributos, Métodos e Integración
- **Atributos propios:** Memoria/RAM, ranuras/buses de circuito de fabricación y capacidad de cola/ensamblaje.
- **Métodos:** `ensamblar_pieza()`, `fabricar_unidad_base()` y `reportar_faltantes()` (`missing_hardware`).
- **Integración:** Opera con esquemas de circuito y plantillas de software; la sobrecarga de rutinas afecta ritmo y temperatura.

========================================================================
📄 ARCHIVO: docs/01_producto/03_entidades/unidades/capa_1_fisica/patch_bot.md
========================================================================
# PATCH-BOT (Dron de Cableado)
- **Capa:** 1 — Física (L1_PHYSICAL: Hardware, Energía y Cableado)
- **Rol:** Conectividad.
- **Función:** Tiende cableado físico (cobre/fibra) e instala repetidores para conectar dispositivos aislados a la red.

## Herencia, Inventario y Progresión
- Hereda stats repartibles por nivel, inventario inspeccionable con límite de espacio y Años de Servicio (`0-10`).
- Sus skills emergen y progresan al tender cableado, instalar repetidores o asegurar enlaces físicos.

## Atributos, Métodos e Integración
- **Atributos propios:** Memoria/RAM, ranuras/buses de circuito de enlace y cadencia de tendido.
- **Métodos:** `tender_cableado()`, `instalar_repetidor()` y `verificar_enlace()`.
- **Integración:** Clave para alta disponibilidad física y despliegue de plantillas `--full-topology` / `--layout-only`.

========================================================================
📄 ARCHIVO: docs/01_producto/03_entidades/unidades/capa_1_fisica/scrap_d.md
========================================================================
# SCRAP-D (Recolector / Desguazador)
- **Capa:** 1 — Física (L1_PHYSICAL: Hardware, Energía y Cableado)
- **Rol:** Logística.
- **Función:** Extrae chatarra electrónica, silicio, cables y celdas de energía para abastecer las obras.

## Herencia, Inventario y Progresión
- Hereda stats repartibles por nivel (priorizando Carga/Buffer I/O y Estabilidad Térmica en sectores de alto riesgo), inventario inspeccionable visible al jugador y Años de Servicio (`0-10`).
- Sus skills emergen y progresan al extraer minerales, recolectar restos o desguazar piezas.

## Atributos, Métodos e Integración
- **Atributos propios:** Memoria/RAM, ranuras/buses de circuito de extracción y capacidad de carga/bodega.
- **Métodos:** `extraer_recurso()`, `desguazar_pieza()` y `transportar_insumos()` respetando estado de integridad (`INTACTO`, `DEGRADADO`, `DAÑADO`).
- **Integración:** Abastece obras, almacenes y fábricas en sectores de Riesgo Bajo a Catastrófico.

========================================================================
📄 ARCHIVO: docs/01_producto/03_entidades/unidades/capa_1_fisica/ups_mule.md
========================================================================
# UPS-MULE (Unidad de Energía)
- **Capa:** 1 — Física (L1_PHYSICAL: Hardware, Energía y Cableado)
- **Rol:** Soporte eléctrico.
- **Función:** Respaldo eléctrico móvil o dedicado que mantiene operativos nodos críticos ante cortes de suministro.

## Herencia, Inventario y Progresión
- Hereda stats repartibles por nivel, inventario inspeccionable con límite de espacio y Años de Servicio (`0-10`).
- Sus skills emergen y progresan al respaldar nodos, gestionar cargas de energía o asistir en traslados.

## Atributos, Métodos e Integración
- **Atributos propios:** Memoria/RAM, ranuras/buses de circuito energético y capacidad de respaldo.
- **Métodos:** `respaldar_nodo()`, `transferir_carga()` y `reportar_autonomia()`.
- **Integración:** Sostiene alta disponibilidad (`HIGH_AVAILABILITY`) en nodos críticos y sectores exigentes.

========================================================================
📄 ARCHIVO: docs/01_producto/03_entidades/unidades/capa_2_enlace/bridge_node.md
========================================================================
# BRIDGE-NODE (Repetidor / Puente de Enlace)
- **Capa:** 2 — Enlace y Estabilidad (L2_LINK_OPS: Tramas, Switches y Salud)
- **Rol:** Extensión de red.
- **Función:** Reenvía tramas entre segmentos cercanos o repara enlaces degradados sin necesidad de tender cable nuevo de inmediato.

## Herencia, Inventario y Progresión
- Hereda stats repartibles por nivel, inventario inspeccionable con límite de espacio y Años de Servicio (`0-10`).
- Sus skills emergen y progresan al enlazar segmentos, reenviar tramas o estabilizar conexiones.

## Atributos, Métodos e Integración
- **Atributos propios:** Memoria/RAM, ranuras/buses de circuito de enlace y alcance/capacidad de retransmisión.
- **Métodos:** `reenviar_trama()`, `enlazar_segmento()` y `estabilizar_enlace()`.
- **Integración:** Extiende el alcance visible en la topología de red y depende del estado de sus piezas y memoria.

========================================================================
📄 ARCHIVO: docs/01_producto/03_entidades/unidades/capa_2_enlace/repair_d.md
========================================================================
# REPAIR-D (Técnico de Campo / Watchdog)
- **Capa:** 2 — Enlace y Estabilidad (L2_LINK_OPS: Tramas, Switches y Salud)
- **Rol:** Mantenimiento.
- **Función:** Patrulla sectores, repara daño físico, disipa sobrecalentamiento y reinicia hardware o enlaces bloqueados.

## Herencia, Inventario y Progresión
- Hereda stats repartibles por nivel, inventario inspeccionable con límite de espacio y Años de Servicio (`0-10`).
- Sus skills emergen y progresan al diagnosticar fallos, reparar piezas/enlaces o disipar calor.

## Atributos, Métodos e Integración
- **Atributos propios:** Memoria/RAM, ranuras/buses de circuito de diagnóstico/mantenimiento y precisión de reparación.
- **Métodos:** `diagnosticar_fallo()`, `reparar_pieza()` y `reiniciar_modulo()` evaluando integridad (`INTACTO`, `DEGRADADO`, `DAÑADO`).
- **Integración:** Mantiene la salud física y de enlace de sectores y unidades; su rendimiento se beneficia de un cableado ordenado.

========================================================================
📄 ARCHIVO: docs/01_producto/04_interfaz/cinematicas/estetica_visual.md
========================================================================
# Estética Visual
Colores Cyberpunk, fuente Red Hat Mono, fondo azul oscuro.

========================================================================
📄 ARCHIVO: docs/01_producto/04_interfaz/flujos/flujo_cinematicas_menu.md
========================================================================
# Flujo de Interfaz
Transición de Cinemática (Kernel Boot) -> Menú Principal (Árbol de directorios).

========================================================================
📄 ARCHIVO: docs/01_producto/04_interfaz/herramientas/ide_circuitos_diagnostico.md
========================================================================
# IDE Mínimo, Editor de Circuitos y Diagnóstico

## IDE Modal de Plantillas (Estilo Vim / Neovim)
- Editor ligero en terminal para redactar, probar y guardar plantillas reutilizables en el catálogo de software y asignarlas a unidades o fábricas por área.
- Muestra errores de compilación simulada, advertencias de saturación de memoria multirrol y progreso de consulta del Catálogo de Referencias (Niveles 1–100).

## Ensamblador Visual de Circuitos y `missing_hardware`
- Vista de ranuras y enlaces para conectar piezas de hardware de forma directa (escalando de conexión simple a rutas separadas/redundantes).
- Al cargar planos de fábricas o perfiles de réplica tras `HACKED`, resalta las piezas faltantes o dañadas (`missing_hardware`) y permite seleccionar sustitutos compatibles.

## Consola de Diagnóstico (Estilo StarCraft)
- Panel de mensajes contextuales que sugiere causas probables ante fallos de compilación, saturación de memoria, enlaces caídos o piezas degradadas.

========================================================================
📄 ARCHIVO: docs/01_producto/04_interfaz/hud/hud_mapa_mundo.md
========================================================================
# HUD Principal y Vista Planetaria

## Indicadores Globales
- **Contexto de sector:** Muestra el nivel de riesgo actual (Riesgo Bajo, Riesgo Intermedio, Riesgo Alto, Riesgo Catastrófico) y alertas ambientales o de amenaza.
- **Estado de `PID 404 / SELF`:** Nivel, puntos de stat disponibles, ocupación de inventario y estado térmico/carga.
- **Alertas críticas en tiempo real:** Temporizador activo de enemigos en estado `DISABLED`, advertencias de inventario lleno y avisos de saturación en unidades.

## Modos de Construcción en Mapa
- **Ejecución directa (`0` unidades):** Marcador de colocación bloque a bloque y consulta rápida de materiales requeridos.
- **Planos espectrales (`>= 1` unidad):** Superposición visual de celdas con estados `OPEN_GHOST`, `CLAIMED_BY_UNIT`, `CLAIMED_BY_PLAYER` y `BUILT` para coordinar obra sin colisiones.

========================================================================
📄 ARCHIVO: docs/01_producto/04_interfaz/hud/inspector_unidades_inventario.md
========================================================================
# Inspector de Unidades, Inventario y Almacenamiento

## Ficha de Unidad y Progresión
- **Stats estilo ARK:** Panel para consultar y asignar puntos de nivel en Ejecución/CPU, Carga/Buffer I/O, Estabilidad Térmica y Concurrencia/Ancho de Banda.
- **Progresión activa:** Listado dinámico de skills emergentes por actividad, Años de Servicio (`0-10`) y consumo actual de memoria/RAM frente a rutinas asignadas.

## Inventario e Identidad en Almacenamiento
- **Inventario inspeccionable:** Visualiza el espacio ocupado y libre de cada unidad o almacén, permitiendo transferir minerales y piezas (`INTACTO`, `DEGRADADO`, `DAÑADO`) con el jugador.
- **Módulo de almacenamiento y OS:** Muestra la plantilla de OS instalada en el almacenamiento físico y advierte explícitamente del borrado de datos/progreso si se flashea un nuevo OS sin respaldo previo.

========================================================================
📄 ARCHIVO: docs/01_producto/04_interfaz/menus/consola_topologia_red.md
========================================================================
# Vista Tipo Packet Tracer (GUI Visual + CLI Exclusiva)

## Acceso y Personalización del Dispositivo
- Se habilita al encender el Dispositivo Consola / Visualizador de Red previamente ensamblado y cargado con su referencia funcional base.
- El jugador puede personalizar únicamente el diseño/disposición visual de su interfaz; la lógica interna del dispositivo permanece bloqueada.

## Panel GUI (Solo Visualización en Tiempo Real)
- Representa nodos, chasis, switches/routers, enlaces activos, puertos habilitados, etiquetas de VLAN/TRUNK y cortes o degradaciones provocadas por hardware `DEGRADADO` o `DAÑADO`.
- No permite mutar parámetros de red mediante clics ni formularios.

## Consola CLI (Única Vía de Administración)
- Terminal integrada para configurar direccionamiento (`IPv4`/`IPv6`, estático/`DHCP`, `DNS`), segmentación (`VLANs`, `TRUNK`, `STP`), túneles (`VPN`) y acceso remoto (`SSH`, `TELNET`).
- Solo admite sesión remota sobre nodos alcanzables por ruta válida y con servicio remoto activo.
