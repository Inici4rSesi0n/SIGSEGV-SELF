# 🎮 SIGSEGV: SELF

[![Rust](https://img.shields.io/badge/Rust-2021-000000?logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![Bevy](https://img.shields.io/badge/Bevy-Engine-6A5ACD?logo=bevy&logoColor=white)](https://bevyengine.org/)
[![PostgreSQL](https://img.shields.io/badge/PostgreSQL-16-336791?logo=postgresql&logoColor=white)](https://www.postgresql.org/)
[![Podman](https://img.shields.io/badge/Container-Podman-purple)](https://podman.io/)
[![License: GPL v3](https://img.shields.io/badge/License-GPLv3-blue.svg)](https://www.gnu.org/licenses/gpl-3.0)

**SIGSEGV: SELF** es un videojuego 2D desarrollado en **Rust** con el motor **Bevy**, distribuido bajo licencia **GPLv3**. El proyecto combina un motor de juego moderno con una base de datos **PostgreSQL 16** contenerizada con **Podman**, y sigue una estructura de documentación organizada por producto, arquitectura y detalles técnicos.

---

## 📋 Requisitos

| Componente | Versión / Notas |
|------------|-----------------|
| **Rust** | Edición 2021 |
| **Podman** | Para ejecutar el contenedor de base de datos |
| **PostgreSQL 16** | Contenedor `sigsegv_db` |

---

## 🚀 Arranque

```bash
# 1. Iniciar el contenedor de base de datos
podman start sigsegv_db

# 2. Compilar y ejecutar el juego
cargo run -p app
```

> 💡 Asegúrate de que el contenedor `sigsegv_db` esté creado y disponible antes de ejecutar el juego. Si es la primera vez, consulta la documentación técnica para los pasos de inicialización.

---

## 📚 Documentación

La documentación del proyecto está organizada en tres grandes áreas:

| Directorio | Contenido |
|------------|-----------|
| **`docs/01_producto/`** | Historia y diseño del juego. |
| **`docs/02_arquitectura/`** | Decisiones arquitectónicas. |
| **`docs/03_tecnico/`** | Stack tecnológico y detalles de implementación. |

---

## 📄 Licencia

Este proyecto está bajo la **GNU General Public License v3.0 (GPLv3)**. Consulta el archivo [`LICENSE`](LICENSE) para más detalles.

---
