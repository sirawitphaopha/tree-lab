#!/usr/bin/env node
// ตัวเฝ้าขนาดไฟล์ ไฟล์กลางไฟล์เดียวใช้ทุกโปรเจกต์ (สกิล file-split)
// 🔴 ห้ามแก้ในโปรเจกต์ แก้ที่ ~/.claude/skills/file-split/tools/file-size.mjs แล้วคัดลอกทับ <โปรเจกต์>/scripts/file-size.mjs
//    ของที่ต่างกันแต่ละโปรเจกต์อยู่ scripts/file-size-allow.json · สำเนาไม่ตรงกับฉบับกลาง ตัวเฝ้าบอกเองในหมายเหตุ
//
// ใช้:  node scripts/file-size.mjs           ตรวจทั้งโปรเจกต์ บอกไฟล์ที่เกินเกณฑ์ กับจำนวนฟังก์ชันยาว
//       node scripts/file-size.mjs --blocks  เหมือนแบบแรก และบอกชื่อฟังก์ชันยาวทุกตัว
//       node scripts/file-size.mjs --staged  ตัวเตือนก่อน commit (.githooks/pre-commit) นับเนื้อตามที่ stage ไว้ เตือนเฉพาะไฟล์ที่แตะ
// เตือนอย่างเดียวทุกระดับ จบด้วยรหัส 0 เสมอ ไม่กัน commit
//
// เกณฑ์อยู่สกิล file-split ข้อ 1 ที่เดียว · โค้ดเกิน 450 บรรทัด แบ่งเฉพาะที่หลายเรื่องปนกัน · เกิน 600 แบ่งตามเรื่อง · ฟังก์ชันเกิน 100 ดูว่าทำหลายอย่างปนกันไหม
// CSS นับจำนวนกฎ เกิน 150 กับ 200 แทน 450 กับ 600
// ไม่นับเทส ไฟล์ *.test.* *.spec.* โฟลเดอร์ __tests__ tests.rs *_tests.rs และโมดูลเทสท้ายไฟล์ Rust (#[cfg(test)] mod …) · ไม่นับโฟลเดอร์ mockups
// วัดฟังก์ชัน Rust ทุกระดับ · ฟังก์ชันระดับบนสุดของ ts js ไม่วัดหน้าจอ React (tsx jsx) ที่ยาวเพราะโครงหน้า (ต้องมีตัวแยกโค้ด rolldown/utils หรือ oxc-parser ใน node_modules ไม่มีข้าม)
//
// file-size-allow.json (ไม่มีไฟล์นี้ก็ได้ ทุกช่องไม่บังคับ)
//   "scan"    โฟลเดอร์ที่นับ ไม่ใส่หาเองจาก SCAN_USUAL ข้างล่าง
//   "skip"    ที่อยู่ที่ขึ้นต้นแบบนี้ไม่นับ เช่น "src/wasm/pkg"
//   "scripts" true นับ scripts/ ด้วย เว้น scripts/hooks
//   "files"   { "<ที่อยู่>": { "max": <เพดาน>, "why": "<เหตุผล>" } } ไฟล์ที่ยอมให้ยาวเกิน 600 · ไฟล์ข้อมูลไม่ต้องใส่ max · เรื่องเดียวจริงใส่ max เท่าความยาวตอนลงรายการ
//   "blocks"  { "<ที่อยู่>": "<เหตุผล>" } ไฟล์ที่ไม่ต้องบอกฟังก์ชันยาว (ไฟล์ที่ยกจากต้นฉบับ)
import { existsSync, readdirSync, readFileSync, statSync } from "node:fs";
import { execSync } from "node:child_process";
import { homedir } from "node:os";
import { join, relative } from "node:path";
import { fileURLToPath } from "node:url";

const WARN = 450,
  MAX = 600,
  CSS_WARN = 150,
  CSS_MAX = 200,
  BLOCK = 100;
// prettier-ignore
const SCAN_USUAL = ["src", "src-tauri/src", "app", "pages", "components", "lib", "server", "worker", "functions", "web/src", "crates", "rust", "engine/src"];
const EXT = /\.(tsx?|jsx?|mjs|cjs|vue|svelte|css|scss|rs)$/;
// prettier-ignore
const NOT_DIR = new Set(["node_modules", "dist", "build", ".next", ".svelte-kit", "coverage", ".wrangler", ".open-next", "vendor", "__tests__", ".git", "mockups"]);

const arg = (a) => process.argv.some((x) => x.trim() === a); // ตัดช่องว่างท้าย กันไฟล์ hook ที่ได้ CRLF ส่ง "--staged\r"
const STAGED = arg("--staged"),
  NAMES = STAGED || arg("--blocks");

const self = fileURLToPath(import.meta.url),
  here = join(self, "..");
let ROOT = join(here, "..");
try {
  // prettier-ignore
  ROOT = execSync("git rev-parse --show-toplevel", { cwd: here, encoding: "utf8", stdio: ["ignore", "pipe", "ignore"] }).trim();
} catch {
  /* ไม่ใช่ git ใช้โฟลเดอร์แม่ของ scripts */
}
const git = (cmd) =>
  execSync(`git -c core.quotepath=off ${cmd}`, {
    cwd: ROOT,
    encoding: "utf8",
    maxBuffer: 1 << 26,
    stdio: ["ignore", "pipe", "ignore"],
  });
const lf = (text) => text.replace(/\r\n/g, "\n");
const notes = [];

/** ค่าตั้งของโปรเจกต์ · ตอน commit อ่านตามที่จะเข้า commit แก้เพดานบนดิสก์โดยไม่ stage แล้วต้องไม่ผ่าน */
const CONF_REL = "scripts/file-size-allow.json";
function readConf() {
  let text = "{}";
  const disk = join(ROOT, CONF_REL);
  if (existsSync(disk)) text = readFileSync(disk, "utf8");
  if (STAGED) {
    try {
      text = git(`show ":${CONF_REL}"`);
    } catch {
      /* ยังไม่อยู่ใน git */
    }
  }
  try {
    return JSON.parse(text);
  } catch (e) {
    notes.push(`อ่าน ${CONF_REL} ไม่ได้ (${e.message}) ใช้ค่าตั้งต้น`);
    return {};
  }
}
const conf = readConf(),
  allow = conf.files ?? {},
  blockAllow = conf.blocks ?? {},
  skip = (conf.skip ?? []).map((s) => s.replaceAll("\\", "/")),
  scan = (conf.scan ?? SCAN_USUAL).filter((d) => existsSync(join(ROOT, d)));

// สำเนาในโปรเจกต์ต้องตรงกับฉบับกลาง · เครื่องที่ไม่มีสกิลในบ้าน (คลาวด์) เทียบกับสำเนาสกิลในโปรเจกต์
const MASTER = ".claude/skills/file-split/tools/file-size.mjs",
  master = [join(homedir(), MASTER), join(ROOT, MASTER)].find((p) => existsSync(p));
if (master && lf(readFileSync(master, "utf8")) !== lf(readFileSync(self, "utf8")))
  notes.push(`ตัวเฝ้านี้ไม่ตรงกับฉบับกลางในสกิล file-split คัดลอก ${master.replaceAll("\\", "/")} มาทับ`);

const langOf = (p) => (/\.[mc]?js$/.test(p) ? "js" : "ts");
let parse = null;
for (const from of ["rolldown/utils", "oxc-parser"]) {
  if (parse) break;
  try {
    const { parseSync } = await import(from);
    parse = (p, text) => parseSync(p, text, { lang: langOf(p) });
  } catch {
    /* โปรเจกต์นี้ไม่มีตัวแยกโค้ดตัวนี้ */
  }
}

// ที่อยู่ไฟล์เทียบด้วย / เสมอ Windows ได้ \ จาก path
const relOf = (p) => relative(ROOT, p).replaceAll("\\", "/");
const isTest = (r) => /\.(test|spec)\.[^/]+$/.test(r) || r.endsWith("/tests.rs") || r.endsWith("_tests.rs");
/** target ข้าง Cargo.toml คือผลคอมไพล์ ที่อื่นเป็นชื่อโฟลเดอร์โค้ดได้ */
const isOutput = (dir, name) => NOT_DIR.has(name) || (name === "target" && existsSync(join(dir, "Cargo.toml")));
const walk = (dir) =>
  readdirSync(dir).flatMap((name) => {
    if (isOutput(dir, name)) return [];
    const p = join(dir, name);
    return statSync(p).isDirectory() ? walk(p) : [p];
  });

let staged = new Set(),
  tracked = null;
if (STAGED) {
  try {
    staged = new Set(git("diff --cached --name-only -z --diff-filter=ACMR").split("\0").filter(Boolean));
    tracked = new Set(git("ls-files -z").split("\0").filter(Boolean));
  } catch {
    /* ไม่ใช่ที่เก็บ git */
  }
}
const code = scan.flatMap((d) => walk(join(ROOT, d))).filter((p) => EXT.test(p));
const scripts =
  conf.scripts && existsSync(join(ROOT, "scripts"))
    ? walk(join(ROOT, "scripts")).filter((p) => /\.m?js$/.test(p) && !relOf(p).startsWith("scripts/hooks/"))
    : [];
const files = [...new Set([...code, ...scripts])].filter((p) => {
  const r = relOf(p);
  return !isTest(r) && !skip.some((s) => r.startsWith(s)) && (!tracked || tracked.has(r) || staged.has(r));
});

/** เนื้อไฟล์ที่นับ · ตอน commit ไฟล์ที่ stage ไว้อ่านจาก index */
function textOf(p) {
  const r = relOf(p);
  if (STAGED && staged.has(r)) {
    try {
      return lf(git(`show ":${r}"`));
    } catch {
      notes.push(`อ่าน ${r} ตามที่ stage ไว้ไม่ได้ นับจากดิสก์แทน`);
    }
  }
  return lf(readFileSync(p, "utf8"));
}

/** บรรทัดที่นับ · Rust ตัดโมดูลเทสเฉพาะเมื่ออยู่ท้ายไฟล์จริง เทสอยู่กลางไฟล์นับทั้งไฟล์ ไม่ให้โค้ดข้างหลังหลุด */
function linesOf(p, text) {
  const all = text.split("\n");
  if (all.at(-1) === "") all.pop();
  if (!p.endsWith(".rs")) return all;
  const from = all.findIndex(
    (l, k) => l.startsWith("#[cfg(test)]") && /^(pub(\([^)]*\))?\s+)?mod\s+\w+\s*\{/.test(all[k + 1] ?? ""),
  );
  if (from < 0) return all;
  const end = all.findIndex((l, k) => k > from + 1 && l.replace(/\s*\/\/.*$/, "").trimEnd() === "}");
  const last = end >= 0 && all.slice(end + 1).every((l) => !l.trim() || /^\s*\/\//.test(l));
  return last ? all.slice(0, from) : all;
}

/** จำนวนกฎของ CSS · ตัวจัดบรรทัดแตกกฎหนึ่งเป็นราวหกบรรทัด นับกฎแล้วจัดหรือยังไม่จัดได้เลขเดียวกัน
    @media @container @supports @layer เป็นกล่องครอบ ไม่นับ · @keyframes หนึ่งชุดนับหนึ่ง */
function cssRules(text) {
  const s = text.replace(/\/\*[\s\S]*?\*\//g, "").replace(/"[^"\n]*"|'[^'\n]*'/g, '""');
  let rules = 0,
    frames = 0;
  const open = [];
  for (const [, before, mark] of s.matchAll(/([^{};]*)([{};])/g)) {
    if (mark === "{") {
      const head = before.trim();
      let kind = "rule";
      if (/^@(-\w+-)?keyframes\b/.test(head)) kind = "frames";
      else if (/^@(media|container|supports|layer|scope)\b/.test(head)) kind = "box";
      if (kind === "frames" || (kind === "rule" && !frames)) rules++;
      if (kind === "frames") frames++;
      open.push(kind);
    } else if (mark === "}" && open.pop() === "frames") frames--;
  }
  return rules;
}

/** ฟังก์ชัน Rust จบที่ } ระดับย่อหน้าเดียวกับบรรทัด fn มีความเห็นต่อท้ายได้ */
function rustFns(lines) {
  const FN = /^( *)(?:pub(?:\([^)]*\))? )?(?:const )?(?:async )?(?:unsafe )?(?:extern "[^"]+" )?fn (\w+)/;
  return lines.flatMap((l, i) => {
    const m = FN.exec(l);
    if (!m || /[;}]\s*$/.test(l)) return []; // ฟังก์ชันบรรทัดเดียว หรือแค่ประกาศ
    const end = lines.findIndex((x, k) => k > i && x.replace(/\s*\/\/.*$/, "").trimEnd() === `${m[1]}}`);
    return end < 0 ? [] : [{ name: m[2], line: i + 1, len: end - i + 1 }];
  });
}

const isFn = (n) => /^(FunctionDeclaration|FunctionExpression|ArrowFunctionExpression)$/.test(n?.type ?? "");
/** ฟังก์ชันที่ประกาศตรง ๆ หรือส่งเข้าตัวห่อ เช่น make(() => { … }) · ตาราง ชนิดข้อมูล และคำสั่งลอยไม่นับ */
const holdsFn = (d) =>
  isFn(d) || (d.declarations ?? []).some(({ init }) => isFn(init) || (init?.arguments ?? []).some(isFn));

/** ฟังก์ชันระดับบนสุดของ ts js */
function scriptFns(p, lines) {
  if (!parse) {
    const why = "ไม่ได้วัดฟังก์ชันของไฟล์ ts js เพราะไม่มี rolldown หรือ oxc-parser ใน node_modules";
    if (!notes.includes(why)) notes.push(why);
    return [];
  }
  const text = lines.join("\n");
  let tree;
  try {
    tree = parse(p, text);
  } catch (e) {
    tree = { errors: [e] };
  }
  if (tree.errors?.length) {
    const why = String(tree.errors[0].message ?? tree.errors[0]).slice(0, 80);
    notes.push(`แยกโค้ด ${relOf(p)} ไม่ได้ ข้ามการวัดฟังก์ชันของไฟล์นี้ (${why})`);
    return [];
  }
  const lineAt = (offset) => text.slice(0, offset).split("\n").length;
  return tree.program.body
    .map((st) => ({ st, d: st.declaration ?? st }))
    .filter(({ d }) => holdsFn(d))
    .map(({ st, d }) => {
      const line = lineAt(st.start);
      return {
        name: d.id?.name ?? d.declarations?.[0]?.id?.name ?? "export default",
        line,
        len: lineAt(st.end) - line + 1,
      };
    });
}

function longFns(p, lines) {
  let all = [];
  if (p.endsWith(".rs")) all = rustFns(lines);
  else if (/\.[mc]?[jt]s$/.test(p)) all = scriptFns(p, lines);
  return all.filter((f) => f.len > BLOCK);
}

const near = [],
  over = [],
  stale = [],
  long = [];
for (const p of files) {
  const rel = relOf(p);
  if (STAGED && !staged.has(rel)) continue;
  const text = textOf(p),
    lines = linesOf(p, text),
    css = p.endsWith(".css"),
    [n, unit, warn, max] = css ? [cssRules(text), "กฎ", CSS_WARN, CSS_MAX] : [lines.length, "บรรทัด", WARN, MAX],
    known = allow[rel];
  if (!blockAllow[rel])
    for (const f of longFns(p, lines)) long.push(`${rel} ${f.name} บรรทัด ${f.line} ยาว ${f.len} บรรทัด`);
  if (known) {
    if (n > (known.max ?? Infinity))
      over.push(`${rel} ${n} ${unit} เกินเพดานในรายการยกเว้น ${known.max} (${known.why}) ดูอีกครั้งว่ายังเป็นเรื่องเดียวไหม`);
    else if (n <= max) stale.push(`${rel} เหลือ ${n} ${unit} ไม่เกิน ${max} แล้ว เอาออกจากรายการยกเว้นได้`);
  } else if (n > max) over.push(`${rel} ${n} ${unit} เกิน ${max}`);
  else if (n > warn) near.push(`${rel} ${n} ${unit}`);
}
const seen = new Set(files.map(relOf));
for (const rel of new Set([...Object.keys(allow), ...Object.keys(blockAllow)]))
  if (!seen.has(rel)) stale.push(`${rel} ไม่มีไฟล์นี้แล้ว เอาออกจากรายการยกเว้น`);

const group = (title, list) => (list.length ? [title, ...list.map((x) => `  ${x}`)] : []);
const where = [...scan, ...(scripts.length ? ["scripts"] : [])].join(" ");
console.log(
  [
    ...group(`ฟังก์ชันเกิน ${BLOCK} บรรทัด ${long.length} ตัว · ดูเฉพาะตัวที่แก้ในงานนี้ ทำหลายอย่างปนกันค่อยแยก`, NAMES ? long : []),
    ...group(
      `เกิน ${WARN} บรรทัด (CSS เกิน ${CSS_WARN} กฎ) ${near.length} ไฟล์ · แบ่งเฉพาะที่หลายเรื่องปนกัน เรื่องเดียวให้อยู่ต่อ`,
      near,
    ),
    ...group("รายการยกเว้นที่ควรเก็บกวาด", stale),
    ...group(
      `เกิน ${MAX} บรรทัด (CSS เกิน ${CSS_MAX} กฎ) ${over.length} ไฟล์ · แบ่งตามเรื่องหลังงานที่สั่งเสร็จ เรื่องเดียวจริงลงรายการยกเว้นแล้วบอกเหตุผล (สกิล file-split ข้อ 1)`,
      over,
    ),
    ...group("หมายเหตุ", notes),
    `ตรวจ ${files.length} ไฟล์ ในโฟลเดอร์ ${where || `(ไม่เจอโฟลเดอร์โค้ด ตั้ง scan ใน ${CONF_REL})`} · เกิน ${MAX} ${over.length} ไฟล์ · เกิน ${WARN} ${near.length} ไฟล์ · ฟังก์ชันเกิน ${BLOCK} ${long.length} ตัว`,
  ].join("\n"),
);
process.exit(0);
