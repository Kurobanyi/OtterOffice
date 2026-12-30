<div align="center">
  <img src="static/img/otteroffice-logo-square.png" alt="OtterOffice" width="160" height="160" />
  <h1>OtterOffice v2.5.2</h1>
  <p><strong>Aplicación de escritorio local para aprender la lógica de Microsoft Office, Access, Power BI y Fabric, con 930 retos diarios (310 por área), simulacros cronometrados, laboratorio offline, certificaciones oficiales y autoactualizador</strong></p>

  <p>
    <img src="https://img.shields.io/badge/Version-2.5.2-informational" alt="Version 2.5.2" />
    <img src="https://img.shields.io/badge/Tauri%20v2-Desktop-orange?logo=tauri&logoColor=white" alt="Tauri v2 Desktop" />
    <img src="https://img.shields.io/badge/M%C3%B3dulos-32%20(Office%20%7C%20Access%20%7C%20BI)-4C57D4" alt="32 Módulos" />
    <img src="https://img.shields.io/badge/Reto%20Diario-930%20Preguntas%20(3%C3%97310)-0F5C6E" alt="930 Preguntas" />
    <img src="https://img.shields.io/badge/Comandos-80%20Referencias-b37b00" alt="80 Referencias" />
    <img src="https://img.shields.io/badge/Auto--Update-Firmado-success" alt="Auto-Update Firmado" />
    <img src="https://img.shields.io/badge/License-MIT-green" alt="MIT License" />
  </p>
</div>

---

## ⚡ ¿Qué es OtterOffice?

**OtterOffice** es una aplicación de escritorio nativa (Windows, hecha con **Rust + Tauri v2**, evolución de *OtterBI*) diseñada para aprender desde la **lógica fundamental** hasta la preparación para certificaciones oficiales en tres áreas:

1. **📘 Microsoft Office** — Word, Excel, PowerPoint, Outlook, Teams y OneDrive.
2. **🗄️ Microsoft Access** — Bases de datos relacionales, normalización, SQL, formularios, informes y macros.
3. **📊 Power BI & Microsoft Fabric** — Preparación para **PL-300**, **PL-900**, **DP-600** y **DP-700**.

Al iniciar la app te pregunta **`¿Qué quieres aprender hoy, {tu nombre}?`** para llevarte directo a tu ruta preferida. Todo el contenido funciona **sin internet** con material original en español; la app únicamente se conecta a **GitHub Releases** para buscar actualizaciones firmadas con Minisign, y los enlaces de certificación abren páginas públicas oficiales de Microsoft Learn en tu navegador.

| Componente | Función |
|---|---|
| `app-ui/index.html` | Interfaz completa (selector inicial, lógica por área, 32 módulos, 930 retos diarios en 3 bancos independientes de 310, simulacros cronometrados, laboratorio offline de Excel/SQL/DAX/Gráficos SVG, buscador global `Ctrl+K`, calendario heatmap, hoja rápida buscable, notas/marcadores por pregunta, 80 comandos/atajos, enlaces oficiales Microsoft Learn, 30 avatares, 3 temas visuales y cliente del autoactualizador). |
| `src-tauri/` | Aplicación nativa de escritorio en **Rust + Tauri v2** con `tauri-plugin-updater` firmado con Minisign, apertura segura de enlaces externos (`open_external_url`) y diálogos nativos de Windows para exportar/importar progreso (`save_progress_file` / `open_progress_file`). |
| `.github/workflows/release-windows.yml` | Validación de bancos (`scripts/validate-questions.mjs`) y gráficos (`scripts/test-charts.mjs`), compilación, firma del instalador NSIS, generación de notas de release desde `CHANGELOG.md` y publicación automática de `latest.json` en cada tag `v*`. |

---

## 🚀 Contenido y Capacidades

### 🧠 Paso 0 · Primero la lógica, luego los módulos
Cada una de las tres áreas abre con una sección visual de **lógica fundamental** antes de entrar a los módulos:
* **Office:** estructura con estilos (Word), tablas y fórmulas dinámicas (Excel), patrón y narrativa visual (PowerPoint), colaboración en nube sin duplicados (Outlook/OneDrive).
* **Access:** por qué una base relacional NO es un Excel (claves primarias, relaciones `1:N` / `N:M`, normalización 1FN–3FN, SQL, formularios seguros e informes PDF).
* **Power BI:** flujo ETL (Power Query) → Modelo estrella (`1:*`) → Motor DAX bajo contexto → Visuales, Apps y RLS.

### 📚 32 Módulos guiados (`Aprende → Practica`)
* **Office (8 módulos):** Word (estilos, correspondencia, revisión), Excel (tablas, `BUSCARX`, matrices dinámicas, tablas dinámicas, Goal Seek), PowerPoint (Patrón, Morph), Outlook y Teams/OneDrive.
* **Access (8 módulos):** tablas y claves, normalización, relaciones e integridad referencial, consultas/totales/parámetros, consultas de acción y SQL (`Nz`, `IIf`), formularios/subformularios, informes PDF, macros y despliegue `.accde`.
* **Power BI & Fabric (16 módulos):** dominios de **PL-300**, más **PL-900**, **DP-600** y **DP-700**.

### 🔥 930 Retos diarios únicos (`3 × 310`)
Tres bancos **separados**:
* **310 preguntas de Microsoft Office** (`10/día`, 31 días sin repetir).
* **310 preguntas de Microsoft Access** (`10/día`, 31 días sin repetir).
* **310 preguntas de Power BI & Fabric** (`10/día`, 31 días sin repetir).
Cada área lleva su propia racha, explicación inmediata, `+10 XP` por acierto y `+25 XP` de bono diario.
* **Repaso de errores por área:** cada pregunta fallada en el reto diario se guarda de forma independiente en su área (`office`, `access` o `bi`) para el día siguiente y se activa desde el botón **Repasar (N)**. Cada sesión muestra hasta 10 preguntas pendientes (las más atrasadas primero) con opciones mezcladas y sin afectar XP ni racha diaria: al acertar avanza `+3 días` → `+7 días` → se elimina de la cola; al fallar reinicia a `+1 día`. Los respaldos anteriores sin `repaso` siguen siendo compatibles al importar.
* **Puntos débiles por área y tema:** el panel inferior del Reto Diario muestra el porcentaje de acierto por tema del área seleccionada (`TRACK_LABELS`), ordenado del más bajo al más alto. Solo cuenta las respuestas del Reto Diario (no del repaso); si un tema tiene menos de 5 respuestas aparece al final como *«Aún sin datos suficientes»*.
* **Simulacro de certificación cronometrado por área:** desde el Reto Diario, el botón **Simulacro (30 preguntas · 25 min)** lanza una sesión aleatoria del área activa (`office`, `access`, `bi`) con opciones mezcladas (conservando `oi`), cronómetro en vivo `MM:SS` (alerta visual `<2 min` y cierre automático al llegar a `00:00`), resultado con puntaje, porcentaje, estado aprobado (`≥70%`), tiempo usado, desglose por tema y repaso solo de errores. Incluye el toggle opcional **Estudio guiado (ver explicación al responder)** para mostrar acierto/error y la explicación (`exp`) de inmediato antes de avanzar, además de **historial por área** (`progress.sim_history`, máx. 20 intentos por área) con mini gráfica SVG de evolución y tabla compacta. No altera la racha ni las 10 diarias.
* **Calendario heatmap de estudio:** registro local diario por área (`progress.study_days`) para visualizar constancia.
* **Atajos de teclado en prácticas y buscador global (`Ctrl+K`):** en Reto Diario, Repaso y Simulacro puedes usar `1–4` para elegir opción, `Enter` para avanzar a la siguiente pregunta y `S` para marcar con estrella (`★`), ignorándose automáticamente cuando escribes en campos de texto o usas teclas modificadoras (`Ctrl`/`Alt`/`Meta`). `Ctrl+K` abre el buscador global de módulos, áreas y herramientas.
* **Notas personales y marcadores por pregunta:** en el Reto Diario, Repaso y Simulacro puedes marcar preguntas con estrella (`★`) y añadir notas breves (`progress.marcadas[area][q]` y `progress.notas[area][q]`), consultarlas desde **Marcadas y notas (N)** en el área activa, e importar respaldos antiguos sin esos campos.

### 🧪 Laboratorio offline y hoja de referencia rápida
Accesible desde la pestaña **Laboratorio** en la navegación principal, 100 % local y sin `eval`:
* **Fórmulas Excel (6 ejercicios):** `SUMA`, `PROMEDIO`, `SI`, `CONTAR.SI`, `BUSCARV`/`BUSCARX` y `MAX`/`MIN` sobre una tabla de ejemplo en pantalla, aceptando fórmulas en español o inglés y separadores `;` o `,`.
* **Hoja de cálculo interactiva (`A1:E5`):** grilla editable 5×5 con barra de fórmulas superior, 2 plantillas (*Presupuesto mensual* y *Ventas trimestrales*), datasets aleatorios, botón **Limpiar** y motor determinista seguro (sin `eval`, con detección de referencias circulares) que soporta `SUMA`/`SUM`, `PROMEDIO`/`AVERAGE`, `MIN`, `MAX`, `CONTAR`/`COUNT`, `CONTAR.SI`/`COUNTIF`, `SI`/`IF` y aritmética de celdas (`+ - * /`) recalculando en vivo.
* **SQL Access (5 ejercicios):** `SELECT`, `WHERE`, `ORDER BY`, `GROUP BY` e `INNER JOIN` sobre `Clientes` y `Pedidos` con validación determinista y vista de la tabla de resultados esperada.
* **DAX Power BI (5 ejercicios):** `CALCULATE`, `SUMX`, `RELATED`, `FILTER` y `DIVIDE` sobre `Ventas` y `Categorias`, con evaluador determinista local (sin `eval`) y pista opcional.
* **Tu propia tabla (CSV) con SQL ejecutable y exportación CSV:** pega líneas CSV o carga un `.csv` local (máx. 200 filas / 512 KB) para obtener vista previa segura (HTML escapado), resumen rápido (filas, columnas, suma, promedio, mínimo y máximo de la primera columna numérica), ejecutar consultas SQL seguras (`SELECT`, `WHERE` con `=`, `!=`, `>`, `>=`, `<`, `<=`, `LIKE`, `ORDER BY ASC|DESC` y `LIMIT`) sobre la tabla `csv` y exportar en formato CSV RFC 4180.
* **Gráficos SVG offline (`renderChartSvg`):** generación local de barras, líneas y torta con parser numérico estricto (`parseChartNumber`), soporte de negativos bajo línea de cero (excluidos en torta con aviso), y selección automática de la primera columna numérica (`pickDefaultValueCol`).
* **Atajos y fórmulas (42 entradas buscables):** referencia rápida de **Excel**, **Word**, **Access** y **Power BI (DAX)** con búsqueda insensible a mayúsculas y tildes, filtro por aplicación y botón **Copiar**.

### 🛠️ 80 Comandos, fórmulas y atajos
Buscador instantáneo con filtro por área (**Office · Access · Power BI**), subcategoría y botón **Copiar**.

### 🎨 Comodidad visual y perfil local
* **10 idiomas de interfaz** desde la cabecera (`Español`, `English`, `Português`, `Français`, `Deutsch`, `Italiano`, `日本語`, `中文`, `Lietuvių`, `हिन्दी`), guardados en `otter_office_lang_v1` y sincronizados con `document.documentElement.lang` (cuando se elige `English`, las descripciones de las 3 áreas y los títulos/resúmenes de los 32 módulos también se muestran en inglés mediante `OTTER_EN_MODULES`, manteniendo los bancos de preguntas originales en español).
* **3 temas visuales** desde la cabecera: **☀️ Claro**, **🌙 Oscuro** y **💧 Descanso visual azul** (sin parpadeo al abrir).
* **Barra de progreso superior**, **timbre suave** (Web Audio API) y **perfil local** con **30 avatares** seleccionables.
* **Constancia de estudio personal:** al completar todos los módulos de una ruta (`Office`, `Access` o `Power BI & Fabric`) aparece el botón **Descargar constancia**, que genera un archivo `.html` autocontenido e imprimible (CSS `@page`/`@media print`, fecha local, nombre escapado, sin recursos externos ni logos de Microsoft). Incluye el aviso *«Constancia de estudio personal. No es una certificación oficial y no está avalada por Microsoft Corporation.»*
* **Respaldo local (`Exportar progreso` / `Importar progreso`):** descarga y restaura `otter_office_progress_v1` en un archivo `OtterOffice-progreso-AAAA-MM-DD.json` (`formato: 1`) usando diálogos nativos de Windows dentro de Tauri v2 (`save_progress_file` / `open_progress_file`, con fallback `Blob`/`<input type="file">` en navegador), límite de 10 MB, validación estricta de tipos, compatibilidad con respaldos sin `stats` o con IDs de módulos antiguos (los IDs desconocidos se ignoran conservando los válidos) y confirmación antes de reemplazar.
* **Enlaces externos seguros (`open_external_url`):** los enlaces de certificaciones de Microsoft Learn y reportes en GitHub se abren en el navegador del sistema con validación estricta `https://` y lista blanca (`learn.microsoft.com`, `github.com`).
* **Reportar error en una pregunta:** cada pregunta (Reto Diario, Repaso y quizzes de módulos) incluye un enlace **«Reportar error en esta pregunta»** que abre un issue pre-rellenado en GitHub (requiere cuenta de GitHub).
* **Validación automática de preguntas en CI (`scripts/validate-questions.mjs`):** el workflow de release falla automáticamente si existen preguntas duplicadas, índices `ans` inválidos, opciones vacías, bancos incompletos, si la opción correcta es estrictamente la más larga o la más corta en más del 40 %, o si las últimas 4 palabras de un distractor se repiten más de 5 veces.

---

## 🎓 Certificaciones oficiales (Microsoft Learn)

> **Verificado en diciembre de 2026.**

### Office & Access (MOS)
* **MO-110 · Word (M365 Apps):** [Página oficial del examen](https://learn.microsoft.com/es-es/credentials/certifications/exams/mo-110/)
* **MOS Associate (M365 Apps — MO-110 / MO-210 / MO-310):** [Certificación](https://learn.microsoft.com/es-es/credentials/certifications/microsoft-office-specialist-associate-m365-apps/) · [Materiales](https://learn.microsoft.com/es-es/training/educator-center/instructor-materials/microsoft-365-apps-certification-preparation-materials)
* **MOS Expert (M365 Apps — MO-111 / MO-211):** [Certificación](https://learn.microsoft.com/es-es/credentials/certifications/microsoft-office-specialist-expert-m365-apps/)
* **MO-500 · Access Expert (Office 2019):** [Certificación](https://learn.microsoft.com/es-es/credentials/certifications/microsoft-office-specialist-expert-2019/)

### Power BI & Microsoft Fabric
* **PL-900 (Opcional · Fundamentos):** [Certificación](https://learn.microsoft.com/es-es/credentials/certifications/power-platform-fundamentals/) · [Guía](https://learn.microsoft.com/es-es/credentials/certifications/resources/study-guides/pl-900)
* **PL-300 (Power BI Data Analyst Associate):** [Certificación](https://learn.microsoft.com/es-es/credentials/certifications/data-analyst-associate/) · [Guía](https://learn.microsoft.com/es-es/credentials/certifications/resources/study-guides/pl-300)
* **DP-600 (Fabric Analytics Engineer Associate):** [Certificación](https://learn.microsoft.com/es-es/credentials/certifications/fabric-analytics-engineer-associate/) · [Guía](https://learn.microsoft.com/es-es/credentials/certifications/resources/study-guides/dp-600)
* **DP-700 (Fabric Data Engineer Associate):** [Certificación](https://learn.microsoft.com/es-es/credentials/certifications/fabric-data-engineer-associate/) · [Guía](https://learn.microsoft.com/es-es/credentials/certifications/resources/study-guides/dp-700)

> **Aviso legal y de derechos de autor:** OtterOffice es una guía educativa independiente con contenido original en español. **No está afiliado, patrocinado ni avalado por Microsoft Corporation** y **no incluye preguntas filtradas ni copias de exámenes**. Microsoft, Windows, Office, Word, Excel, PowerPoint, Outlook, Teams, OneDrive, Access, Power BI, Microsoft Fabric y Microsoft Learn son marcas comerciales de Microsoft Corporation.

---

## 💻 Instalación y Autoactualizador

### Usuarios (Windows 10/11)
1. Descarga **`OtterOffice_2.5.2_x64-setup.exe`** desde [Releases](https://github.com/Kurobanyi/OtterOffice/releases) (recomendado para recibir actualizaciones automáticas firmadas).
2. También está disponible **`OtterOffice.exe`** (portable).
3. Al abrir la app, comprueba automáticamente si hay una nueva versión en GitHub Releases verificando firma **Minisign** (o pulsa **Buscar actualizaciones** en el pie de página).

> **Aviso de SmartScreen:** al no contar con firma EV/OV comercial, Windows puede mostrar «Editor desconocido» al ejecutar el instalador. Verifica la integridad antes de abrirlo.

### Compilar desde el código
```bash
git clone https://github.com/Kurobanyi/OtterOffice.git
cd OtterOffice
cargo install tauri-cli --version "^2" --locked
cargo tauri build
```

---

## 📄 Licencia

Distribuido bajo licencia [MIT](LICENSE).
