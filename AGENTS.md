---
description: Reglas del workspace OtterOffice.
---

# Reglas de OtterOffice

## Regla de Commits en Git (Obligatoria)
- **En cada commit se debe especificar explícitamente qué se agregó** (además de lo corregido o modificado, si aplica).
- Evita mensajes ambiguos o genéricos.

## Arquitectura
- **App nativa de escritorio:** la interfaz vive en `app-ui/index.html` y se empaqueta con **Tauri v2** (`src-tauri/`).
- **Aprendizaje local y contenido original:** funciona sin internet para estudiar, sin servidores propios ni volcados de exámenes con derechos de autor. Se conecta únicamente a GitHub Releases para buscar actualizaciones firmadas con Minisign; los enlaces externos apuntan a páginas públicas oficiales de Microsoft Learn.
- **Autoactualizador firmado:** cada tag `v*` compila y firma el instalador NSIS mediante GitHub Actions (`.github/workflows/release-windows.yml`) generando `latest.json`.
