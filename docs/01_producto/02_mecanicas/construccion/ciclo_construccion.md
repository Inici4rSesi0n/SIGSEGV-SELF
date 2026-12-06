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
