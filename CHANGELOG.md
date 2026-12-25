# Changelog

Todos los cambios notables de **OtterOffice** se documentan en este archivo.

El formato sigue la convención de [Keep a Changelog](https://keepachangelog.com/es-ES/1.1.0/) y las versiones siguen [Versionado Semántico](https://semver.org/lang/es/).

## [v2.3.0] - 2026-12-25

### Agregado
- **Interfaz en 10 idiomas (`OTTER_I18N`):** soporte de cabecera para `Español`, `English`, `Português`, `Français`, `Deutsch`, `Italiano`, `日本語`, `中文`, `Lietuvių` y `हिन्दी`, guardado en `otter_office_lang_v1` con aviso sutil cuando se elige un idioma distinto de `es` (contenido educativo en español).
- **Notas de release automáticas en GitHub Actions:** extracción automática del cuerpo del release desde `CHANGELOG.md` según el tag actual en `.github/workflows/release-windows.yml` (con fallback limpio).
- **Pestaña DAX (Power BI) en el Laboratorio:** 5 ejercicios interactivos (`CALCULATE`, `SUMX`, `RELATED`, `FILTER`, `DIVIDE`) sobre `Ventas` y `Categorias`, con evaluador determinista local (sin `eval`) y pista opcional.
- **Importador CSV propio en el Laboratorio (Excel/SQL):** permite pegar líneas CSV o cargar un `.csv` local con límites seguros, vista previa escapada y resumen rápido (filas, columnas, suma, promedio, mínimo y máximo de la primera columna numérica).
- **Modo «Estudio guiado» en el Simulacro cronometrado:** toggle opcional para ver inmediatamente si cada respuesta es correcta o incorrecta junto con su explicación (`exp`) antes de pasar a la siguiente pregunta.

## [v2.2.0] - 2026-12-24

### Agregado
- **Simulacro de certificación cronometrado por área:** 30 preguntas aleatorias con opciones mezcladas, temporizador `MM:SS` de 25 minutos, alerta visual `< 2 min`, cierre automático, desglose por tema y repaso solo de errores.
- **Laboratorio offline Excel y SQL:** 6 ejercicios de fórmulas Excel (español o inglés, `;` o `,`), 5 ejercicios de SQL Access sobre `Clientes` y `Pedidos`, y hoja de referencia rápida buscable de 42 atajos y fórmulas.
- **Notas personales y marcadores por pregunta:** guardado local de estrellas (`★`) y notas breves en Reto Diario, Repaso y Simulacro (`progress.marcadas` y `progress.notas`).

### Modificado
- Actualización de versión a `2.2.0` en `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json` y `README.md`.

## [v2.1.0] - 2026-12-24

### Agregado
- **Repaso de errores por área** con programación espaciada (`+1`, `+3`, `+7` días).
- **Panel de puntos débiles** por área y tema basado en el Reto Diario.
- **Constancia de estudio personal** descargable en HTML imprimible al completar una ruta.
- **Respaldo local JSON** (`Exportar progreso` / `Importar progreso`) con validación estricta.
- **Validador automático de preguntas en CI** (`scripts/validate-questions.mjs`) y enlace «Reportar error en esta pregunta».

### Modificado
- Reescritura manual de distractores en los bancos de preguntas para equilibrar longitudes y evitar repeticiones.
- Actualización de versión a `2.1.0` en `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json` y `README.md`.
