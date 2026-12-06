# Balance: Estados de Enemigo, Hackeo y Réplica (Fase 4)

## Transiciones de Estado Hostil
- **DESTROYED:** Pérdida severa de código fuente y mayor degradación del hardware interno.
- **DISABLED:** Ventana temporal en tiempo real. Permite extraer hardware (letal para el objetivo) o intentar extender el tiempo asumiendo riesgo creciente de detección y autodestrucción inmediata.
- **HACKED:** Solo accesible desde `DISABLED`. Permite obtener código fuente, descubrir la plantilla de OS enemiga, capturar la unidad o generar un perfil de réplica.

## Probabilidad, Racha y `missing_hardware`
- La probabilidad de éxito en pruebas de hackeo varía según el tipo de prueba, el nivel de skill y el historial/similitud; una racha de 10 éxitos consecutivos lleva la probabilidad al 100 %, mientras que un fallo aplica penalización.
- Al intentar replicar una unidad hackeada, el sistema compara piezas requeridas contra inventario/almacén y reporta `missing_hardware` para piezas faltantes o dañadas.
