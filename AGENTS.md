---
description: Reglas del workspace OtterOffice.
---

# Reglas de OtterOffice

## Regla de Commits en Git (Obligatoria)
- **En cada commit se debe especificar explícitamente qué se agregó** (además de lo corregido o modificado, si aplica).
- Evita mensajes ambiguos o genéricos.

## Arquitectura
- **App nativa de escritorio:** la interfaz vive en `app-ui/index.html` y se empaqueta con **Tauri v2** (`src-tauri/`).
- **100% local y contenido original:** sin servidores propios ni volcados de exámenes con derechos de autor; los enlaces externos apuntan únicamente a páginas públicas oficiales de Microsoft Learn.
- **Autoactualizador firmado:** cada tag `v*` compila y firma el instalador NSIS mediante GitHub Actions (`.github/workflows/release-windows.yml`) generando `latest.json`.
