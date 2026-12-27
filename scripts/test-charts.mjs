#!/usr/bin/env node
import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const htmlPath = path.join(__dirname, "..", "app-ui", "index.html");
const src = fs.readFileSync(htmlPath, "utf8");

const fnBlock = src.match(
  /function parseChartNumber\(raw\)[\s\S]*?function renderChartSvg\(type, series, valName, isEn, palette\)[\s\S]*?\n  \}/
);
assert.ok(fnBlock, "No se encontraron parseChartNumber/pickDefaultValueCol/renderChartSvg en app-ui/index.html");

const escapeHtml = (t) =>
  String(t).replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;");

const { parseChartNumber, pickDefaultValueCol, formatChartVal, renderChartSvg } = new Function(
  "escapeHtml",
  `${fnBlock[0]}; return { parseChartNumber, pickDefaultValueCol, formatChartVal, renderChartSvg };`
)(escapeHtml);

// --- Caso 4: parser numérico estricto ---
{
  // Punto y coma a la vez -> el último es decimal
  assert.equal(parseChartNumber("1,234.56"), 1234.56);
  assert.equal(parseChartNumber("1.234,56"), 1234.56);
  assert.equal(parseChartNumber("1,234,567.89"), 1234567.89);
  assert.equal(parseChartNumber("1.234.567,89"), 1234567.89);

  // Un solo separador -> decimal
  assert.equal(parseChartNumber("12,5"), 12.5);
  assert.equal(parseChartNumber("12.5"), 12.5);
  assert.equal(parseChartNumber("-0,75"), -0.75);
  assert.equal(parseChartNumber(".5"), 0.5);
  assert.equal(parseChartNumber("1,250"), 1.25);

  // Separadores repetidos -> miles
  assert.equal(parseChartNumber("1,000,000"), 1000000);
  assert.equal(parseChartNumber("1.000.000"), 1000000);
  assert.equal(parseChartNumber("-2.500.000"), -2500000);

  // Monedas y espacios (incluyendo NBSP)
  assert.equal(parseChartNumber("$1,250.50"), 1250.5);
  assert.equal(parseChartNumber("-$ 45,50"), -45.5);
  assert.equal(parseChartNumber("$ -45,50"), -45.5);
  assert.equal(parseChartNumber("€ 1 250,75"), 1250.75);
  assert.equal(parseChartNumber("1\u00A0500,25 €"), 1500.25);
  assert.equal(parseChartNumber("₡ 25 000"), 25000);
  assert.equal(parseChartNumber("USD 99.95"), 99.95);
  assert.equal(parseChartNumber("120.00 EUR"), 120);

  // Lo que no sea número se excluye (null)
  assert.equal(parseChartNumber("=1+1"), null);
  assert.equal(parseChartNumber("=SUMA(A1:A5)"), null);
  assert.equal(parseChartNumber(""), null);
  assert.equal(parseChartNumber("   "), null);
  assert.equal(parseChartNumber("Norte"), null);
  assert.equal(parseChartNumber("12abc"), null);
  assert.equal(parseChartNumber("1.2.3"), null);
  assert.equal(parseChartNumber("1,2.3.4"), null);
  assert.equal(parseChartNumber("--5"), null);
  assert.equal(parseChartNumber("12-3"), null);
  assert.equal(parseChartNumber("12 34"), null);
}

// --- Caso 5: negativos en barras y líneas (bajo línea de cero), excluidos con aviso en torta ---
{
  const series = [
    { label: "Ene", value: 100 },
    { label: "Feb", value: -50 },
    { label: "Mar", value: 50 },
  ];

  // Barras: incluye línea de cero, barra positiva encima de y0 y barra negativa debajo de y0
  const bar = renderChartSvg("bar", series, "Balance", false);
  assert.ok(bar.svgHtml.includes('class="chart-zero-line"'), "Barras debe dibujar línea de cero");
  const zeroMatch = bar.svgHtml.match(/class="chart-zero-line"[^>]*y1="([0-9.]+)"/);
  assert.ok(zeroMatch, "Debe existir y1 en la línea de cero");
  const y0 = Number(zeroMatch[1]);
  const rects = [...bar.svgHtml.matchAll(/<rect x="[0-9.]+" y="([0-9.]+)" width="[0-9.]+" height="([0-9.]+)"/g)].map(
    (m) => ({ y: Number(m[1]), h: Number(m[2]) })
  );
  assert.equal(rects.length, 3);
  assert.ok(rects[0].y < y0, "Barra positiva (+100) debe comenzar arriba de la línea de cero");
  assert.ok(Math.abs(rects[1].y - y0) < 0.2 && rects[1].h > 10, "Barra negativa (-50) debe nacer en y0 hacia abajo");
  assert.ok(bar.svgHtml.includes(">-50<"), "Barras debe mostrar etiqueta -50");

  // Líneas: punto negativo por debajo de y0
  const line = renderChartSvg("line", series, "Balance", false);
  assert.ok(line.svgHtml.includes('class="chart-zero-line"'), "Líneas debe dibujar línea de cero");
  const lineZero = Number(line.svgHtml.match(/class="chart-zero-line"[^>]*y1="([0-9.]+)"/)[1]);
  const circles = [...line.svgHtml.matchAll(/<circle cx="[0-9.]+" cy="([0-9.]+)"/g)].map((m) => Number(m[1]));
  assert.equal(circles.length, 3);
  assert.ok(circles[0] < lineZero, "Punto +100 arriba de cero");
  assert.ok(circles[1] > lineZero, "Punto -50 debajo de cero");

  // Torta: excluye negativos e informa explícitamente
  const pie = renderChartSvg("pie", series, "Balance", false);
  assert.ok(pie.notice.includes("excluye 1 valor(es) negativo(s)"), "Torta debe indicar exclusión de negativos");
  assert.ok(pie.notice.includes("Feb (-50)"), "Aviso debe mencionar la serie negativa");
  assert.equal(pie.legendSeries.length, 2, "Solo los 2 positivos quedan en la torta");
  assert.ok(!pie.svgHtml.includes("Feb:"), "La serie negativa no debe dibujarse en la torta");

  // Torta con todos negativos -> sin SVG roto y con aviso
  const pieAllNeg = renderChartSvg("pie", [{ label: "Pérdida", value: -30 }], "Balance", false);
  assert.equal(pieAllNeg.svgHtml, "");
  assert.ok(pieAllNeg.notice.includes("excluye 1"));
}

// --- Caso 6: columna por defecto elige primera columna cuyos valores no vacíos son TODOS numéricos ---
{
  const headers = ["Region", "Producto", "Nota", "Ingresos", "Costo"];
  const rows = [
    ["Norte", "Laptop", "", "$1,200.50", "700"],
    ["Sur", "Monitor", "Pendiente", "850,25", "500"],
    ["Centro", "Teclado", "", "400", "220"],
  ];
  // Col 1 ("Producto") es texto; Col 2 ("Nota") tiene celdas vacías y un texto ("Pendiente") -> NO debe elegirse
  // Col 3 ("Ingresos") tiene todos los valores no vacíos numéricos -> DEBE elegirse (índice 3)
  assert.equal(pickDefaultValueCol(headers, rows, 0), 3);

  // Si todas las columnas excepto texto están vacías o son texto -> devuelve -1
  const textOnly = [
    ["A", "", "hola"],
    ["B", "  ", "mundo"],
  ];
  assert.equal(pickDefaultValueCol(["C1", "C2", "C3"], textOnly, 0), -1);

  // Columna con algunos vacíos y el resto numéricos válidos sí califica
  const sparseNum = [
    ["A", "texto", ""],
    ["B", "texto", "12,5"],
    ["C", "texto", "-4"],
  ];
  assert.equal(pickDefaultValueCol(["Label", "Desc", "Delta"], sparseNum, 0), 2);
}

console.log("[OK] Todos los tests de OtterOffice (parser numérico, SVG negativos y columna por defecto) pasaron.");
