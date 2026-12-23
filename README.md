<div align="center">
  <img src="static/img/otterbi-logo-square.png" alt="OtterBI" width="160" height="160" />
  <h1>OtterBI v1.0</h1>
  <p><strong>Aplicación de escritorio local para entender la lógica de Power BI, prepararte para el examen PL-300 y avanzar hacia Microsoft Fabric (DP-600 y DP-700)</strong></p>

  <p>
    <img src="https://img.shields.io/badge/Version-1.0.0-informational" alt="Version 1.0.0" />
    <img src="https://img.shields.io/badge/Tauri%20v2-Desktop-orange?logo=tauri&logoColor=white" alt="Tauri v2 Desktop" />
    <img src="https://img.shields.io/badge/PL--300-16%20M%C3%B3dulos-F2C811?logo=powerbi&logoColor=black" alt="PL-300 16 Módulos" />
    <img src="https://img.shields.io/badge/Reto%20Diario-310%20Preguntas-0F5C6E" alt="Reto Diario 310 Preguntas" />
    <img src="https://img.shields.io/badge/Comandos-40%20Referencias-b37b00" alt="40 Referencias" />
    <img src="https://img.shields.io/badge/Auto--Update-Firmado-success" alt="Auto-Update Firmado" />
    <img src="https://img.shields.io/badge/License-MIT-green" alt="MIT License" />
  </p>
</div>

---

## ⚡ ¿Qué es OtterBI?

**OtterBI** es una aplicación de escritorio nativa (Windows, hecha con **Rust + Tauri v2**) diseñada para que cualquier persona aprenda **Power BI desde la lógica fundamental** hasta estar lista para presentar **Microsoft Certified: Power BI Data Analyst Associate (PL-300)** y las certificaciones siguientes del ecosistema **Microsoft Fabric**.

Todo el contenido educativo es **100% original en español** y funciona localmente sin servidores ni cuentas externas. El progreso, el tema visual y tu perfil se guardan en `localStorage`.

| Componente | Función |
|---|---|
| `app-ui/index.html` | Interfaz completa (lógica BI, 16 módulos, 310 retos diarios, 40 comandos DAX/M, ruta de certificaciones, 30 avatares, 3 temas visuales y cliente del autoactualizador). |
| `src-tauri/` | Aplicación nativa de escritorio en **Rust + Tauri v2** con `tauri-plugin-updater` firmado con Minisign. |
| `.github/workflows/release-windows.yml` | Compilación, firma del instalador NSIS y publicación automática de `latest.json` en cada tag `v*`. |

---

## 🚀 Contenido y Capacidades

### 1. 🧠 Paso 0 · La lógica detrás de Power BI
Antes de memorizar menús o funciones, la pantalla principal explica las 4 piezas del flujo mental de Power BI:
1. **ETL (Power Query / Lenguaje M):** limpiar y normalizar antes de cargar.
2. **Modelo en estrella (`1:*`):** separar hechos y dimensiones con dirección de filtro única.
3. **Motor DAX:** medidas dinámicas bajo contexto de fila y de filtro (`CALCULATE`).
4. **Entrega y seguridad:** visualización clara, Workspaces, Apps y RLS.

### 2. 📚 16 Módulos guiados (Aprende → Practica)
Cada módulo combina **analogía de Oli BI**, **conceptos clave**, **código/diagrama**, **trampa típica de examen** y **escenarios prácticos**:
* **Preparar datos (PL-300 · 25–30%):** Orígenes/modos (Import, DirectQuery, Dual), perfilado, limpieza M, Merge/Append y Query Folding.
* **Modelar datos (PL-300 · 25–30%):** Esquema en estrella, tabla Calendario y `USERELATIONSHIP`, DAX esencial y contextos, `CALCULATE`, inteligencia de tiempo y optimización VertiPaq.
* **Visualizar y analizar (PL-300 · 25–30%):** Elección de gráficos y accesibilidad, interactividad/marcadores/tooltips, IA visual (`Key influencers`, `Decomposition tree`, anomalías).
* **Gestionar y proteger (PL-300 · 15–20%):** Workspaces, Apps, gateway, actualización incremental (`RangeStart`/`RangeEnd`), RLS dinámico y etiquetas Purview.
* **Certificaciones siguientes (Fabric):** **PL-900**, **DP-600** (Fabric Analytics Engineer) y **DP-700** (Fabric Data Engineer).

### 3. 🔥 Reto diario · 310 preguntas únicas
* **10 preguntas nuevas cada día** durante **31 días sin repetir**, con mezcla determinística mensual.
* **Explicación inmediata** en cada respuesta, **`+10 XP` por acierto**, **`+25 XP` de bono diario** y contador de **racha**.

### 4. 🛠️ Comandos DAX, Power Query M y conceptos (40 referencias)
* Buscador instantáneo, filtro por categoría y botón **Copiar** en un clic.

### 5. 🎨 Comodidad visual y sonido
* **3 temas visuales** con cambio en un clic desde la cabecera: **☀️ Claro**, **🌙 Oscuro** y **💧 Descanso visual azul** (sin parpadeo al iniciar).
* **Barra de progreso superior**, **timbre suave** (Web Audio API) con botón de silencio y **perfil local** con **30 avatares** seleccionables.

---

## 🎓 Enlaces oficiales de Microsoft Learn

Cuando estés listo para presentar tu examen o consultar el temario vigente, OtterBI redirige directamente a las páginas públicas oficiales de Microsoft Learn:

* **PL-900 (Opcional · Fundamentos):** [Certificación](https://learn.microsoft.com/es-es/credentials/certifications/power-platform-fundamentals/) · [Guía de estudio](https://learn.microsoft.com/es-es/credentials/certifications/resources/study-guides/pl-900)
* **PL-300 (Meta principal · Power BI Data Analyst Associate):** [Certificación](https://learn.microsoft.com/es-es/credentials/certifications/data-analyst-associate/) · [Guía de estudio](https://learn.microsoft.com/es-es/credentials/certifications/resources/study-guides/pl-300)
* **DP-600 (Siguiente · Fabric Analytics Engineer Associate):** [Certificación](https://learn.microsoft.com/es-es/credentials/certifications/fabric-analytics-engineer-associate/) · [Guía de estudio](https://learn.microsoft.com/es-es/credentials/certifications/resources/study-guides/dp-600)
* **DP-700 (Avanzado · Fabric Data Engineer Associate):** [Certificación](https://learn.microsoft.com/es-es/credentials/certifications/fabric-data-engineer-associate/) · [Guía de estudio](https://learn.microsoft.com/es-es/credentials/certifications/resources/study-guides/dp-700)

> **Aviso legal y de derechos de autor:** OtterBI es una guía educativa independiente con contenido original en español. No está afiliado, patrocinado ni avalado por Microsoft Corporation, y **no contiene preguntas filtradas ni copias de exámenes**. Power BI, Microsoft Fabric, PL-900, PL-300, DP-600 y DP-700 son marcas comerciales de Microsoft Corporation.

---

## 💻 Instalación y Autoactualizador

### Usuarios (Windows 10/11)
1. Descarga **`OtterBI_1.0.0_x64-setup.exe`** desde [Releases](https://github.com/Kurobanyi/OtterBI/releases) (recomendado para recibir actualizaciones automáticas firmadas).
2. También está disponible **`OtterBI.exe`** (versión portable).
3. Al abrir la app, OtterBI comprueba automáticamente si hay una nueva versión en GitHub Releases (también puedes pulsar **Buscar actualizaciones** en el pie de página).

### Compilar desde el código
```bash
git clone https://github.com/Kurobanyi/OtterBI.git
cd OtterBI
cargo install tauri-cli --version "^2" --locked
cargo tauri build
```

---

## 📄 Licencia

Distribuido bajo licencia [MIT](LICENSE).
