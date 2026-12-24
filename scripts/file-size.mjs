#!/usr/bin/env node
// ตัวเฝ้าขนาดไฟล์ ฉบับกลางของสกิล file-split (ยกจากชั้นหนัง scripts/file-size.mjs BUGS ข้อ 153 155 173 · ทำเป็นฉบับกลาง BUGS ข้อ 499.1)
// คัดลอกไปวางที่ <โปรเจกต์>/scripts/file-size.mjs · ค่าตั้งของโปรเจกต์อยู่ scripts/file-size-allow.json (ไม่มีก็ได้)
//
// ใช้:  node scripts/file-size.mjs           ตรวจทั้งโปรเจกต์ บอกไฟล์ที่ใกล้ถึงเวลาแบ่ง ควรแบ่ง และก้อนยาว
//       node scripts/file-size.mjs --staged  ตัวเตือนก่อน commit (.githooks/pre-commit) นับเนื้อตามที่ stage ไว้ เตือนเฉพาะไฟล์ที่แตะ
// เตือนอย่างเดียวทุกระดับ จบด้วยรหัส 0 เสมอ ไม่กัน commit
//
// เกณฑ์ CSS นับจำนวนกฎ เกิน 150 ใกล้ถึงเวลาแบ่ง เกิน 200 ควรแบ่ง · โค้ดอื่นนับบรรทัด ดูบรรทัดถัดไป
// เกณฑ์ เกิน 450 บรรทัด ใกล้ถึงเวลาแบ่ง · เกิน 600 ควรแบ่ง (บอกจุดตัดที่ใกล้กลางไฟล์) · ก้อนเกิน 200 บรรทัด แยกเป็นส่วนย่อย
// ไม่นับเทส ไฟล์ *.test.* *.spec.* โฟลเดอร์ __tests__ tests.rs *_tests.rs และโมดูลเทสท้ายไฟล์ Rust (#[cfg(test)] mod …)
// ก้อน = ฟังก์ชัน Rust ทุกระดับ · คำสั่งระดับบนสุดของ ts tsx js jsx (ต้องมีตัวแยกโค้ด rolldown/utils หรือ oxc-parser ใน node_modules ไม่มีข้าม)
//
// file-size-allow.json (ทุกช่องไม่บังคับ)
//   "scan"   โฟลเดอร์ที่นับ (ตั้งต้นหาเองจาก src src-tauri/src app pages components lib server worker functions)
//   "skip"   ที่อยู่ที่ขึ้นต้นแบบนี้ไม่นับ เช่น "src/mockups/"
//   "files"  { "<ที่อยู่>": { "max": <เพดาน>, "why": "<เหตุผล>" } } ไฟล์ที่ยอมให้ยาวเกิน 600 เพดานคือความยาวตอนลงรายการ ห้ามโตต่อ
//   "blocks" { "<ที่อยู่>": "<เหตุผล>" } ไฟล์ที่ไม่ต้องเตือนก้อนยาว (ไฟล์ข้อมูล ไฟล์ที่ยกจากต้นฉบับ)
import { readdirSync, readFileSync, statSync, existsSync } from "node:fs";
import { join, relative } from "node:path";
import { execSync } from "node:child_process";
import { fileURLToPath } from "node:url";

const WARN = 450, MAX = 600, BLOCK = 200;
const arg = (a) => process.argv.some((x) => x.trim() === a);
const STAGED = arg("--staged");

const here = join(fileURLToPath(import.meta.url), "..");
let ROOT = join(here, "..");
try { ROOT = execSync("git rev-parse --show-toplevel", { cwd: here, encoding: "utf8", stdio: ["ignore", "pipe", "ignore"] }).trim(); } catch { /* ไม่ใช่ git ใช้โฟลเดอร์แม่ของ scripts */ }

const git = (cmd) => execSync(`git -c core.quotepath=off ${cmd}`, { cwd: ROOT, encoding: "utf8", maxBuffer: 1 << 26, stdio: ["ignore", "pipe", "ignore"] });
const CONF_REL = "scripts/file-size-allow.json";
const confText = () => {
  if (STAGED) { try { return git(`show ":${CONF_REL}"`); } catch { /* ยังไม่อยู่ใน git */ } }
  const p = join(ROOT, CONF_REL);
  return existsSync(p) ? readFileSync(p, "utf8") : "{}";
};
let conf = {};
try { conf = JSON.parse(confText()); } catch (e) { console.log(`อ่าน ${CONF_REL} ไม่ได้ (${e.message}) ใช้ค่าตั้งต้น`); }
const allow = conf.files ?? {}, blockAllow = conf.blocks ?? {};
const SKIP = (conf.skip ?? []).map((s) => s.replace(/\\/g, "/"));
const SCAN = (conf.scan ?? ["src", "src-tauri/src", "app", "pages", "components", "lib", "server", "worker", "functions"]).filter((d) => existsSync(join(ROOT, d)));

const notes = [];
let parse = null;
try { const m = await import("rolldown/utils"); parse = (p, t) => m.parseSync(p, t, { lang: langOf(p) }); } catch {
  try { const m = await import("oxc-parser"); parse = (p, t) => m.parseSync(p, t, { lang: langOf(p) }); } catch { /* ไม่มีตัวแยกโค้ด */ }
}
function langOf(p) { return p.endsWith(".tsx") ? "tsx" : p.endsWith(".ts") ? "ts" : p.endsWith(".jsx") ? "jsx" : "js"; }

const EXT = /\.(tsx?|jsx?|mjs|cjs|vue|svelte|css|scss|rs)$/;
const NOT_DIR = new Set(["node_modules", "dist", "build", ".next", ".svelte-kit", "target", "coverage", ".wrangler", ".open-next", "vendor", "__tests__", ".git", "mockups"]);
const relOf = (p) => relative(ROOT, p).split("\\").join("/");
const isTest = (r) => /\.(test|spec)\.[^/]+$/.test(r) || r.endsWith("/tests.rs") || /_tests\.rs$/.test(r);
const walk = (d) => readdirSync(d).flatMap((n) => {
  if (NOT_DIR.has(n)) return [];
  const p = join(d, n);
  return statSync(p).isDirectory() ? walk(p) : [p];
});

let staged = new Set(), tracked = null;
if (STAGED) {
  try {
    staged = new Set(git("diff --cached --name-only -z --diff-filter=ACMR").split("\0").filter(Boolean));
    tracked = new Set(git("ls-files -z").split("\0").filter(Boolean));
  } catch { /* ไม่ใช่ที่เก็บ git */ }
}
const files = [...new Set(SCAN.flatMap((d) => walk(join(ROOT, d))))]
  .filter((p) => { const r = relOf(p); return EXT.test(r) && !isTest(r) && !SKIP.some((s) => r.startsWith(s)); })
  .filter((p) => !tracked || tracked.has(relOf(p)) || staged.has(relOf(p)));

const textOf = (p) => {
  const r = relOf(p);
  if (STAGED && staged.has(r)) { try { return git(`show ":${r}"`); } catch { notes.push(`อ่าน ${r} ตามที่ stage ไว้ไม่ได้ นับจากดิสก์แทน`); } }
  return readFileSync(p, "utf8");
};

/** จำนวนบรรทัดที่นับ · Rust ตัดโมดูลเทสเฉพาะเมื่ออยู่ท้ายไฟล์จริง (เทสอยู่กลางไฟล์นับทั้งไฟล์ ไม่ให้โค้ดข้างหลังหลุด) */
function count(p) {
  const L = textOf(p).replace(/\r\n/g, "\n").split("\n");
  const all = L.length - (L[L.length - 1] === "" ? 1 : 0);
  if (p.endsWith(".rs")) {
    const i = L.findIndex((l, k) => /^#\[cfg\(test\)\]/.test(l) && /^(pub(\([^)]*\))?\s+)?mod\s+\w+\s*\{/.test(L[k + 1] ?? ""));
    if (i >= 0) {
      const j = L.findIndex((l, k) => k > i + 1 && l.replace(/\s*\/\/.*$/, "").trimEnd() === "}");
      if (j >= 0 && L.slice(j + 1).every((l) => !l.trim() || /^\s*\/\//.test(l))) return i;
    }
  }
  return all;
}

/** CSS นับจำนวนกฎ ไม่นับบรรทัด (BUGS ข้อ 733) · Prettier แตกกฎหนึ่งเป็นราวหกบรรทัด ไฟล์เดิมยาวขึ้นราวสี่เท่าครึ่งทั้งที่เนื้อเท่าเดิม นับกฎแล้วจัดหรือยังไม่จัดได้เลขเดียวกัน
    150 กฎจัดแล้วราว 900 บรรทัด · @media @container @supports @layer เป็นกล่องครอบ ไม่นับเป็นกฎ จังหวะใน @keyframes ไม่นับ */
const CSS_WARN = 150, CSS_MAX = 200;
function cssRules(text) {
  const s = text.replace(/\/\*[\s\S]*?\*\//g, "").replace(/"[^"\n]*"|'[^'\n]*'/g, '""');
  let rules = 0, frames = 0;
  const open = [];
  for (const m of s.matchAll(/([^{};]*)([{};])/g)) {
    if (m[2] === "{") {
      const head = m[1].trim(), kind = /^@keyframes\b|^@-\w+-keyframes\b/.test(head) ? "frames" : /^@(media|container|supports|layer|scope)\b/.test(head) ? "box" : "rule";
      if (kind === "frames") { rules++; frames++; } else if (kind === "rule" && !frames) rules++;
      open.push(kind);
    } else if (m[2] === "}" && open.pop() === "frames") frames--;
  }
  return rules;
}
/** ขนาดของไฟล์ตามหน่วยของมัน กับเกณฑ์ของหน่วยนั้น */
const sizeOf = (p, lines) => (p.endsWith(".css") ? { n: cssRules(textOf(p)), unit: "กฎ", warn: CSS_WARN, max: CSS_MAX } : { n: lines, unit: "บรรทัด", warn: WARN, max: MAX });

/** จุดตัดที่แนะนำ เส้นแบ่งหัวข้อหรือฟังก์ชันระดับบนสุดที่ใกล้กลางไฟล์ที่สุด */
function cutHint(p, n) {
  const L = textOf(p).replace(/\r\n/g, "\n").split("\n").slice(0, n);
  const marks = L.map((l, i) => ((p.endsWith(".css") && /^\/\*/.test(l)) || /^(\/\*|\/\/)\s?-{4,}/.test(l) || /^(export\s+)?(default\s+)?(async\s+)?(function|class)\s/.test(l) || /^(pub(\([^)]*\))?\s+)?(async\s+)?fn\s/.test(l) ? i : -1)).filter((i) => i > 0);
  if (!marks.length) return "";
  const best = marks.reduce((a, b) => (Math.abs(b - n / 2) < Math.abs(a - n / 2) ? b : a));
  return ` · จุดตัดที่ใกล้กลางไฟล์ บรรทัด ${best + 1}: ${L[best].trim().slice(0, 60)}`;
}

/** ก้อนที่ยาวเกิน BLOCK บรรทัด */
function longBlocks(p, n) {
  const L = textOf(p).replace(/\r\n/g, "\n").split("\n").slice(0, n);
  const out = [];
  if (p.endsWith(".rs")) {
    const FN = /^( *)(?:pub(?:\([^)]*\))? )?(?:const )?(?:async )?(?:unsafe )?(?:extern "[^"]+" )?fn (\w+)/;
    for (let i = 0; i < L.length; i++) {
      const m = L[i].match(FN);
      if (!m || /\}\s*$/.test(L[i]) || /;\s*$/.test(L[i])) continue;
      const close = m[1] + "}";
      let j = i + 1;
      while (j < L.length && L[j].replace(/\s*\/\/.*$/, "").trimEnd() !== close) j++;
      if (j < L.length && j - i + 1 > BLOCK) out.push({ name: m[2], line: i + 1, len: j - i + 1 });
    }
    return out;
  }
  if (!/\.(tsx?|jsx?|mjs|cjs)$/.test(p)) return out;
  if (!parse) { if (!notes.some((x) => x.startsWith("ไม่ได้วัดก้อน"))) notes.push("ไม่ได้วัดก้อนยาวของไฟล์ ts tsx js เพราะไม่มี rolldown หรือ oxc-parser ใน node_modules"); return out; }
  const text = L.join("\n");
  let r;
  try { r = parse(p, text); } catch (e) { notes.push(`แยกโค้ด ${relOf(p)} ไม่ได้ (${String(e.message).slice(0, 80)})`); return out; }
  if (r.errors?.length) { notes.push(`แยกโค้ด ${relOf(p)} ไม่ได้ ข้ามการวัดก้อนของไฟล์นี้`); return out; }
  const starts = [0];
  for (let i = 0; i < text.length; i++) if (text[i] === "\n") starts.push(i + 1);
  const lineOf = (o) => { let lo = 0, hi = starts.length - 1; while (lo < hi) { const m = (lo + hi + 1) >> 1; if (starts[m] <= o) lo = m; else hi = m - 1; } return lo; };
  for (const st of r.program.body) {
    const a = lineOf(st.start), b = lineOf(st.end);
    if (b - a + 1 <= BLOCK) continue;
    const d = st.declaration ?? st;
    const name = d.id?.name ?? d.declarations?.[0]?.id?.name ?? (st.type === "ExportDefaultDeclaration" ? "export default" : st.type);
    out.push({ name, line: a + 1, len: b - a + 1 });
  }
  return out;
}

const warn = [], fail = [], stale = [], blocks = [];
for (const p of files) {
  const rel = relOf(p), lines = count(p), { n, unit, warn: near, max } = sizeOf(p, lines), a = allow[rel];
  if (!blockAllow[rel] && (!STAGED || staged.has(rel))) for (const b of longBlocks(p, lines)) blocks.push(`${rel} ${b.name} บรรทัด ${b.line} ยาว ${b.len} บรรทัด`);
  if (a) {
    if (n > a.max) fail.push(`${rel} ${n} ${unit} เกินเพดานในรายการยกเว้น ${a.max} (${a.why})${cutHint(p, lines)}`);
    else if (n <= max) stale.push(`${rel} เหลือ ${n} ${unit} ไม่เกิน ${max} แล้ว เอาออกจากรายการยกเว้นได้`);
    continue;
  }
  if (n > max) fail.push(`${rel} ${n} ${unit} เกิน ${max}${cutHint(p, lines)}`);
  else if (n > near) warn.push(`${rel} ${n} ${unit}`);
}
for (const rel of Object.keys(allow)) if (!files.some((p) => relOf(p) === rel)) stale.push(`${rel} ไม่มีไฟล์นี้แล้ว เอาออกจากรายการยกเว้น`);
for (const rel of Object.keys(blockAllow)) if (!files.some((p) => relOf(p) === rel)) stale.push(`${rel} ไม่มีไฟล์นี้แล้ว เอาออกจากรายการยกเว้นก้อนยาว`);

// ตอน commit เตือนเฉพาะไฟล์ที่แตะ ไม่พิมพ์รายการเดิมซ้ำทุก commit
const touched = (x) => staged.has(x.split(" ")[0]);
if (STAGED) { warn.splice(0, warn.length, ...warn.filter(touched)); fail.splice(0, fail.length, ...fail.filter(touched)); }
const out = [];
if (blocks.length) out.push(`ก้อนยาว (เกิน ${BLOCK} บรรทัด) ${blocks.length} ก้อน แยกเป็นส่วนย่อยตอนแตะ ไม่ต้องถามก่อน (สกิล file-split)`, ...blocks.map((x) => "  " + x));
if (warn.length) out.push(`ใกล้ถึงเวลาแบ่ง (โค้ดเกิน ${WARN} บรรทัด CSS เกิน ${CSS_WARN} กฎ) ${warn.length} ไฟล์ แบ่งตอนแตะไฟล์นั้น ไม่ต้องถามก่อน`, ...warn.map((x) => "  " + x));
if (stale.length) out.push("รายการยกเว้นที่ควรเก็บกวาด", ...stale.map((x) => "  " + x));
if (fail.length) out.push(`ควรแบ่ง (เกิน ${MAX} บรรทัด) ${fail.length} ไฟล์ · เตือนอย่างเดียว ไม่กัน commit · แบ่งตามความหมาย ไม่ต้องถามก่อน (สกิล file-split)`, ...fail.map((x) => "  " + x));
if (notes.length) out.push("หมายเหตุ", ...notes.map((x) => "  " + x));
out.push(`ตรวจ ${files.length} ไฟล์ ในโฟลเดอร์ ${SCAN.join(" ") || "(ไม่เจอโฟลเดอร์โค้ด ตั้ง scan ใน " + CONF_REL + ")"} · ควรแบ่ง ${fail.length} · ใกล้ถึงเวลาแบ่ง ${warn.length} · ก้อนยาว ${blocks.length}`);
console.log(out.join("\n"));
process.exit(0);
