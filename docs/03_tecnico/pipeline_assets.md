# 🎨 Pipeline de Assets

[![Rust](https://img.shields.io/badge/Rust-2021-000000?logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![Bevy](https://img.shields.io/badge/Engine-Bevy-6A5ACD?logo=bevy&logoColor=white)](https://bevyengine.org/)
[![Format](https://img.shields.io/badge/Output-PNG%20%2B%20JSON-informational)](https://www.json.org/)
[![License: GPL v3](https://img.shields.io/badge/License-GPLv3-blue.svg)](https://www.gnu.org/licenses/gpl-3.0)

Pipeline determinista para la generación de **spritesheets PNG** y **metadatos JSON** a partir de archivos de texto plano `.spritebox`. Forma parte del ecosistema **SIGSEGV: SELF** y está diseñado para integrarse de forma nativa con el motor **Bevy**.

---

## 🛠️ Herramienta

**`spritebox`** convierte texto plano (`.spritebox`) en **spritesheets PNG** y **metadatos JSON deterministas**, garantizando que una misma fuente produzca siempre la misma salida (reproducibilidad bit a bit).

---

## 📁 Estructura de Directorios

| Directorio | Contenido |
|------------|-----------|
| **`assets/source/`** | Archivos fuente `.spritebox` (versionados en Git). |
| **`assets/sprites/`** | Salida generada: `PNG` + `JSON`. |

> 💡 Solo los archivos de `assets/source/` deben versionarse en Git. La carpeta `assets/sprites/` contiene artefactos generados.

---

## 🔄 Flujo de Trabajo

1. **Editar o crear** un archivo en `assets/source/`.
2. **Ejecutar el generador:**

   ```bash
   cargo run -p assets-builder --bin build_assets
   ```

3. **Cargar los PNG/JSON** resultantes en Bevy mediante `AssetServer`.

---

## 📝 Sintaxis Esencial

| Elemento | Sintaxis | Descripción |
|----------|----------|-------------|
| **Paleta** | `palette NOMBRE` + líneas indentadas `clave #rrggbb` o `transparent` | Define un conjunto de colores reutilizables. |
| **Sprite** | `sprite NOMBRE ANCHOxALTO palette=PALETA` + filas de claves indentadas | Define un sprite como matriz de claves de paleta. |
| **Sprite derivado** | `sprite NOMBRE = OTRO:modificador` | Deriva de un sprite existente (ej. `:flip_x`). |
| **Animación** | `animation NOMBRE loop\|once` + una línea por frame indentada: `sprite ticks` | Define una animación como secuencia de sprites con duración. |

> ⚠️ **Importante:** Todas las líneas que pertenecen a un bloque (`palette`, `sprite`, `animation`) deben estar **indentadas con al menos 1 espacio**. El parser interpreta las líneas no indentadas como nuevas directivas.

---

## 🧩 Ejemplo Mínimo

```spritebox
palette dawn
  . transparent
  k #1a1c2c
  o #f4b41b
  y #ffe478
  w #ffffff

sprite coin 8x8 palette=dawn
  ..kkkk..
  .kooyyk.
  kooyywok
  kooyyook
  kooooook
  kooooyk.
  .koooyk.
  ..kkkk..
```

Este ejemplo produce un sprite de moneda de **8×8 píxeles** llamado `coin`. Al ejecutar el generador, se crearán `coin.png` y `coin.json` en `assets/sprites/`.

---

## ✅ Verificación Final

Antes de hacer commit, ejecuta las comprobaciones de calidad del proyecto:

```bash
cargo check
cargo clippy --all-targets -- -D warnings
```

Ambos comandos deben finalizar **sin errores** ni **warnings**.

