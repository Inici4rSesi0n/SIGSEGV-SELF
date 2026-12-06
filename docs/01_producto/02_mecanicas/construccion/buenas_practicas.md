# Bonificaciones por Buenas Prácticas de Infraestructura
Las habitaciones no tienen un arquetipo rígido predefinido; sus bonificaciones emergen al evaluar la disposición interna frente a buenas prácticas técnicas:
- **Gestión Térmica (Pasillos Fríos / Calientes):** Dejar espacio libre alrededor de racks y ubicar sistemas de ventilación o enfriamiento reduce el thermal throttling y el desgaste de hardware.
- **Alta Disponibilidad (HIGH_AVAILABILITY):** Conectar nodos críticos mediante doble enlace físico (PATCH-BOT) o respaldarlos con una unidad UPS-MULE evita desconexiones en la vista RTS ante cortes de energía o daño de cable.
- **Segmentación y Seguridad Física:** Aislar servidores principales en recintos cerrados con puerta controlada y lejos de zonas de alto tránsito reduce interferencias electromagnéticas y dificulta intrusiones o sabotajes físicos.
- **Cableado Estructurado vs. Enredo:** Trazar enlaces ordenados por bordes o canaletas disminuye la latencia local y evita obstruir el desplazamiento de drones de mantenimiento (REPAIR-D).
