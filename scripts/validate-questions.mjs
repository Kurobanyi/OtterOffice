#!/usr/bin/env node
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const htmlPath = path.resolve(__dirname, "..", "app-ui", "index.html");
const html = fs.readFileSync(htmlPath, "utf8");

const MAX_LONGEST_RATIO = 0.40;
const MAX_SHORTEST_RATIO = 0.40;
const MAX_TAIL4_REPEAT = 5;
const EXPECTED_DAILY_MIN = 310;
const EXPECTED_MODULES_MIN = 32;

const dailyMatch = html.match(/window\.OTTER_DAILY\s*=\s*(\{[\s\S]*?\n\});/);
const modsMatch = html.match(/window\.OTTER_MODULES\s*=\s*(\[[^\n]+);/);

if (!dailyMatch) {
  console.error("ERROR: No se encontró window.OTTER_DAILY en app-ui/index.html");
  process.exit(1);
}
if (!modsMatch) {
  console.error("ERROR: No se encontró window.OTTER_MODULES en app-ui/index.html");
  process.exit(1);
}

const daily = Function(`"use strict"; return (${dailyMatch[1]});`)();
const modules = JSON.parse(modsMatch[1]);

let failed = false;

function lastFourWords(text) {
  const words = text
    .toLowerCase()
    .replace(/[.,;:!?¿¡"'()\[\]{}«»]/g, "")
    .trim()
    .split(/\s+/)
    .filter(Boolean);
  if (words.length < 4) return null;
  return words.slice(-4).join(" ");
}

function checkBank(name, items, minCount) {
  const errors = [];
  if (!Array.isArray(items) || items.length < minCount) {
    errors.push(`banco incompleto: ${Array.isArray(items) ? items.length : 0} (mínimo ${minCount})`);
  }
  const seen = new Set();
  const tail4Counts = new Map();
  let duplicates = 0;
  let longestCount = 0;
  let shortestCount = 0;
  const list = Array.isArray(items) ? items : [];

  for (let i = 0; i < list.length; i++) {
    const q = list[i];
    if (!q || typeof q.q !== "string" || !q.q.trim()) {
      errors.push(`[${i}] pregunta vacía o inválida`);
      continue;
    }
    if (seen.has(q.q)) {
      duplicates++;
      if (duplicates <= 5) errors.push(`[${i}] pregunta duplicada: "${q.q.slice(0, 60)}"`);
    }
    seen.add(q.q);

    if (!Array.isArray(q.opts) || q.opts.length < 2) {
      errors.push(`[${i}] menos de 2 opciones`);
      continue;
    }
    if (q.opts.some((o) => typeof o !== "string" || !o.trim())) {
      errors.push(`[${i}] contiene opción vacía o no-texto`);
    }
    if (!Number.isInteger(q.ans) || q.ans < 0 || q.ans >= q.opts.length) {
      errors.push(`[${i}] índice ans inválido: ${String(q.ans)}`);
      continue;
    }
    const lens = q.opts.map((o) => o.trim().length);
    const maxLen = Math.max(...lens);
    const minLen = Math.min(...lens);
    const correctLen = lens[q.ans];
    if (correctLen === maxLen && lens.filter((l) => l === maxLen).length === 1) {
      longestCount++;
    }
    if (correctLen === minLen && lens.filter((l) => l === minLen).length === 1) {
      shortestCount++;
    }
    for (let oi = 0; oi < q.opts.length; oi++) {
      if (oi === q.ans) continue;
      const tail = lastFourWords(q.opts[oi]);
      if (tail) tail4Counts.set(tail, (tail4Counts.get(tail) || 0) + 1);
    }
  }

  const ratioLong = list.length ? longestCount / list.length : 0;
  const ratioShort = list.length ? shortestCount / list.length : 0;
  const pctLong = (ratioLong * 100).toFixed(1);
  const pctShort = (ratioShort * 100).toFixed(1);
  if (ratioLong > MAX_LONGEST_RATIO) {
    errors.push(`la correcta es estrictamente la más larga en ${pctLong}% (${longestCount}/${list.length}), máximo permitido ${MAX_LONGEST_RATIO * 100}%`);
  }
  if (ratioShort > MAX_SHORTEST_RATIO) {
    errors.push(`la correcta es estrictamente la más corta en ${pctShort}% (${shortestCount}/${list.length}), máximo permitido ${MAX_SHORTEST_RATIO * 100}%`);
  }

  const repeatedTails = [...tail4Counts.entries()]
    .filter(([, count]) => count > MAX_TAIL4_REPEAT)
    .sort((a, b) => b[1] - a[1]);
  if (repeatedTails.length > 0) {
    errors.push(`${repeatedTails.length} finales de 4 palabras se repiten más de ${MAX_TAIL4_REPEAT} veces en distractores (máx: "${repeatedTails[0][0]}" = ${repeatedTails[0][1]}x)`);
    repeatedTails.slice(0, 8).forEach(([tail, count]) => errors.push(`  final repetido (${count}x): "${tail}"`));
  }

  const status = errors.length === 0 ? "OK" : "FAIL";
  console.log(`[${status}] ${name}: ${list.length} preguntas | duplicadas: ${duplicates} | más larga: ${longestCount} (${pctLong}%) | más corta: ${shortestCount} (${pctShort}%) | finales >${MAX_TAIL4_REPEAT}x: ${repeatedTails.length}`);
  if (errors.length > 0) {
    failed = true;
    errors.slice(0, 15).forEach((e) => console.error(`  - ${e}`));
    if (errors.length > 15) console.error(`  ... y ${errors.length - 15} errores más`);
  }
}

if (modules.length < EXPECTED_MODULES_MIN) {
  console.error(`[FAIL] OTTER_MODULES: ${modules.length} módulos (mínimo ${EXPECTED_MODULES_MIN})`);
  failed = true;
} else {
  console.log(`[OK] OTTER_MODULES: ${modules.length} módulos`);
}

for (const area of ["office", "access", "bi"]) {
  checkBank(`OTTER_DAILY.${area}`, daily[area], EXPECTED_DAILY_MIN);
}

const moduleQuestions = [];
for (const mod of modules) {
  if (Array.isArray(mod.quiz)) moduleQuestions.push(...mod.quiz);
}
checkBank("OTTER_MODULES[*].quiz", moduleQuestions, 60);

if (failed) {
  console.error("\nValidación de preguntas FALLÓ.");
  process.exit(1);
}
console.log("\nValidación de preguntas completada sin errores.");
