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
