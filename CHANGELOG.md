# Changelog

Todos los cambios notables de **OtterOffice** se documentan en este archivo.

El formato sigue la convención de [Keep a Changelog](https://keepachangelog.com/es-ES/1.1.0/) y las versiones siguen [Versionado Semántico](https://semver.org/lang/es/).

## [Sin publicar]

## [v2.5.2] - 2026-12-30

### Agregado
- **Exportación nativa de CSV y constancias HTML en Tauri v2 (`src-tauri/src/main.rs`):** nuevo comando `save_text_file` con `SaveFileDialog` WinForms para `.json`, `.csv` y `.html` (límite de 10 MB y validación de nombre/contenido) más prueba unitaria `validates_csv_and_html_exports`.
- **Workflow de integración continua (`.github/workflows/ci.yml`):** ejecuta en cada `push` y `pull_request` `scripts/validate-questions.mjs`, `scripts/test-charts.mjs`, `cargo fmt --check`, `cargo clippy -- -D warnings` y `cargo test` en Windows.

### Corregido
- **Descargas de tablas CSV y constancias de estudio en WebView2 (`app-ui/index.html`):** `downloadCsvFile` (resultados SQL, hoja de cálculo y pestaña de datos) y `downloadCertificate` ahora utilizan `save_text_file` dentro de Tauri v2 (conservando el fallback `Blob` en navegador).

## [v2.5.1] - 2026-12-28

### Corregido
- **Exportar e importar progreso en Tauri v2 (`src-tauri/src/main.rs`, `app-ui/index.html`):** añadidos comandos nativos sin dependencias externas `save_progress_file` y `open_progress_file` (con `SaveFileDialog`/`OpenFileDialog` de Windows via PowerShell `-STA`, `CREATE_NO_WINDOW`, validación estricta de nombre `.json`, contenido JSON objeto y límite de 10 MB, más tests unitarios `validates_progress_filename_strictly`, `validates_progress_payload_json_and_size` y `reads_progress_file_with_size_limit`). Los botones `#btn-export-progress` y `#btn-import-progress` ahora invocan los comandos nativos dentro de Tauri (mostrando confirmación con la ruta guardada o errores claros), comparten `handleImportedProgressText` y conservan el fallback `Blob`/`<input type="file">` en navegador.
- **Enlaces de certificaciones y reportes externos (`src-tauri/src/main.rs`, `app-ui/index.html`):** añadido comando Tauri nativo `open_external_url` (sin nuevas dependencias, con validación estricta `https://` y lista blanca `learn.microsoft.com` / `github.com`) y listener delegado de clic en `app-ui/index.html` para abrir `<a href="https://...">` en el navegador del sistema. Añadidos tests unitarios `allows_microsoft_learn_and_github_https` y `rejects_non_https_and_other_hosts`.

## [v2.5.0] - 2026-12-26

### Agregado
- **Suite de pruebas automatizadas para gráficos (`scripts/test-charts.mjs`):** cubre el parser numérico estricto (`parseChartNumber`), barras/líneas con negativos bajo línea de cero, exclusión de negativos en torta y selección de columna numérica por defecto (`pickDefaultValueCol`).
- **Buscador global `Ctrl+K`, pestaña «Gráficos SVG» offline, exportación CSV RFC 4180, datasets aleatorios y calendario heatmap por área (`progress.study_days`)** en `app-ui/index.html`.

### Corregido
- **Parser numérico de gráficos (`parseChartNumber` en `app-ui/index.html`):** reemplaza el recorte por regex; cuando hay punto y coma a la vez toma el último como decimal, un único separador se interpreta como decimal, separadores repetidos como miles, admite símbolos de moneda y espacios, y excluye valores no numéricos (como `=1+1` o texto).
- **Valores negativos en gráficos SVG (`renderChartSvg`):** barras y líneas dibujan los valores negativos por debajo de una línea de cero explícita; el gráfico de torta los excluye y muestra un aviso claro.
- **Columna de valores por defecto (`pickDefaultValueCol`):** elige la primera columna cuyos valores no vacíos son todos numéricos, evitando seleccionar columnas de texto con celdas vacías.

## [v2.4.0] - 2026-12-25

### Agregado
- **Mini hoja de cálculo interactiva (`A1:E5`) en el Laboratorio:** nueva sub-pestaña **Hoja de cálculo** con grilla editable 5×5, barra de fórmulas superior, 2 plantillas de ejemplo (*Presupuesto mensual* y *Ventas trimestrales*), botón **Limpiar** y motor determinista de fórmulas sin `eval` con detección de referencias circulares (`SUMA`/`SUM`, `PROMEDIO`/`AVERAGE`, `MIN`, `MAX`, `CONTAR`/`COUNT`, `CONTAR.SI`/`COUNTIF`, `SI`/`IF` y aritmética de celdas `+ - * /`) recalculando en vivo.
- **Consultas SQL ejecutables sobre CSV propio en el Laboratorio:** campo SQL y botón **Ejecutar sobre CSV** dentro del bloque **Tu propia tabla (CSV)** con evaluador determinista local (`SELECT *` o columnas, `WHERE` con `=`, `!=`, `>`, `>=`, `<`, `<=`, `LIKE`, `ORDER BY ASC|DESC` y `LIMIT N`) y resultados escapados en tabla HTML.
- **Historial de simulacros por área y atajos de teclado:** guardado local en `progress.sim_history[area]` (hasta 20 intentos por área, compatible con respaldos anteriores sin `sim_history`), mini gráfica SVG de evolución + tabla compacta en Simulacro/Reto Diario, y atajos de teclado (`1–4` opción, `Enter` siguiente pregunta, `S` marcar ★) con leyenda discreta en Reto Diario, Repaso y Simulacro.
- **Traducciones al inglés para áreas y los 32 módulos (`OTTER_EN_MODULES`):** descripciones de Paso 0 de las 3 áreas (`office`, `access`, `bi`), etiquetas de tracks y títulos/resúmenes de los 32 módulos traducidos al inglés cuando el idioma activo es `en`, conservando intactos los bancos de preguntas.
- **Paridad i18n en los 10 idiomas (`OTTER_I18N`):** 28 nuevas claves añadidas con paridad exacta en `es, en, pt, fr, de, it, ja, zh, lt, hi`.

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
