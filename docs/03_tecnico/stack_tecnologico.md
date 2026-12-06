====================================================================
STACK TECNOLÓGICO - DESARROLLO DE VIDEOJUEGO (BEVY / RUST)
====================================================================

[ LENGUAJE Y MOTOR ]
- Rust: Lenguaje de programación principal (rendimiento y seguridad de memoria).
- Bevy (v0.18): Motor de videojuegos basado en ECS (Entity-Component-System), sin editor gráfico.
- Cargo Workspace: Gestión de proyectos multi-módulo para forzar la separación de capas arquitectónicas.

[ ARQUITECTURA Y PATRONES DE DISEÑO ]
- Clean Architecture / Hexagonal: Separación de conceptos mediante un núcleo de dominio aislado y adaptadores ECS.
- Plugins de Bevy: Mecanismo de modularidad e inyección de dependencias (equivalente a módulos de Spring).
- Eventos de Bevy: Comunicación desacoplada entre sistemas; base para la futura capa de red.
- Patrón de Estados (States): Gestión del flujo del juego (Splash, Title, Gameplay, Cinematic, Pause).
- Escenas como Código (Scene-as-Code): Niveles y cinemáticas definidos en archivos de texto (RON) versionables.

[ RENDERIZADO, GUI Y EFECTOS VISUALES ]
- WGSL: Lenguaje de shaders nativo para efectos de post-procesado (dithering/tramado).
- bevy_prototype_lyon: Dibujo programático de formas vectoriales 2D en la interfaz.
- bevy_egui: UI inmediata para menús, HUD y cajas de diálogo de cinemáticas.
- bevy_dither_post_process: Plugin para aplicar el efecto visual de tramado.
- bevy_tweening: Interpolación de propiedades (posición, escala, color) para animaciones suaves en cinemáticas y UI.

[ GENERACIÓN DE ASSETS (TEXTO A PÍXEL) ]
- Spritebox: Herramienta local (Rust) que convierte texto plano a spritesheets, animaciones y metadatos JSON.

[ PERSISTENCIA Y BASE DE DATOS ]
- PostgreSQL: Base de datos relacional para guardado de estados.
- bevy_persistence_database: Crate para mapear entidades del ECS a PostgreSQL.
- refinery: Herramienta de migración de esquemas (equivalente a Flyway).

[ OBSERVABILIDAD Y DEPURACIÓN EN TIEMPO DE EJECUCIÓN ]
- tracing: Framework de logging estructurado y spans para diagnóstico proactivo del núcleo de negocio.
- bevy_remote (BRP): Protocolo JSON-RPC para inspeccionar y modificar el ECS en vivo desde la terminal.

[ TESTING, CALIDAD Y CI/CD ]
- cargo test: Testing nativo.
- cargo nextest: Test runner de alto rendimiento para CI local.
- cargo clippy: Linter de Rust para buenas prácticas y detección de antipatrones.
- bevy_lint: Linter específico de Bevy para antipatrones del ECS.
- criterion: Framework de benchmarking para medir el rendimiento de la lógica pura.
- cargo-deny: Automatización para verificar la compatibilidad de licencias (GPLv3) y la seguridad de dependencias.

[ HERRAMIENTAS DE TERMINAL Y OPTIMIZACIÓN ]
- cargo-watch: Recompilación automática al detectar cambios.
- cargo flamegraph: Perfilado de CPU para identificar cuellos de botella.

[ NETWORKING (PREPARACIÓN FUTURA) ]
- bevy_replicon / lightyear: Arquitectura de eventos y componentes replicables preparada para el futuro.
====================================================================
