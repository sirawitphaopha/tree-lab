// โหลดภาพถ่ายตัวจริงจาก Wikimedia Commons มาไว้เทียบ เก็บที่ reference/ ในเครื่องเท่านั้น ไม่ขึ้น git
// node models/butterflies/refs.mjs            ทุกชนิดในตาราง SPECIES.md
// node models/butterflies/refs.mjs owl glass  เฉพาะบางชนิด
import { mkdirSync, readFileSync, writeFileSync, existsSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const out = join(here, "../../reference/butterflies");
const API = "https://commons.wikimedia.org/w/api.php";
const HEAD = { "User-Agent": "butterfly-reference-fetcher/1.0" };
const MOST = 10;
/** ภาพต้องใหญ่พอเห็นเส้นกับจุดบนปีก ภาพย่อทำให้วาดลายผิด */
const WIDE = 1920;
const rest = (ms) => new Promise((r) => setTimeout(r, ms));
const plain = (html) =>
  (html ?? "")
    .replace(/<[^>]*>/g, "")
    .replace(/\s+/g, " ")
    .trim();

async function get(url, tries = 6) {
  for (let i = 0; i < tries; i++) {
    const r = await fetch(url, { headers: HEAD, signal: AbortSignal.timeout(30_000) }).catch(() => null);
    if (r?.ok) return r;
    await rest((Number(r?.headers.get("retry-after")) || 2 ** i) * 1000);
  }
  throw new Error(`โหลดไม่ได้ ${url}`);
}

async function ask(how) {
  const q = new URLSearchParams({
    action: "query",
    format: "json",
    prop: "imageinfo",
    iiprop: "url|extmetadata|mime",
    iiurlwidth: String(WIDE),
    ...how,
  });
  for (let i = 0; i < 5; i++) {
    const answer = await (await get(`${API}?${q}`)).json();
    // เว็บตอบว่าแน่น รอแล้วถามใหม่
    if (!answer.error) return Object.values(answer.query?.pages ?? {}).sort((a, b) => (a.index ?? 0) - (b.index ?? 0));
    await rest(3000 * (i + 1));
  }
  return [];
}

/** บางชนิดเปลี่ยนชื่อ หมวดเดิมว่างแล้วชี้ไปหมวดใหม่ */
async function home(latin) {
  const q = new URLSearchParams({
    action: "query",
    format: "json",
    prop: "revisions",
    rvprop: "content",
    rvslots: "main",
    titles: `Category:${latin}`,
  });
  const page = Object.values((await (await get(`${API}?${q}`)).json()).query?.pages ?? {})[0];
  const text = page?.revisions?.[0]?.slots?.main?.["*"] ?? "";
  return text.match(/category ?redirect\s*\|\s*(?:1=)?(?::?Category:)?([^}|\n]+)/i)?.[1].trim() ?? latin;
}

/** หมวดของชนิดนั้นโดยตรงก่อน ไม่พอดูไฟล์ที่ชื่อขึ้นต้นด้วยชนิดนั้น แล้วค่อยใช้ช่องค้นหาซึ่งแน่นบ่อย */
async function photos(latin) {
  const own = await ask({
    generator: "categorymembers",
    gcmtitle: `Category:${await home(latin)}`,
    gcmtype: "file",
    gcmlimit: "50",
  });
  if (own.length >= MOST) return own;
  own.push(...(await ask({ generator: "allimages", gaiprefix: latin.replaceAll(" ", "_"), gailimit: "50" })));
  if (own.length >= MOST) return own;
  return [
    ...own,
    ...(await ask({ generator: "search", gsrnamespace: "6", gsrlimit: "30", gsrsearch: `${latin} filetype:bitmap` })),
  ];
}

/** ภาพที่บอกด้านชัดเจนมาก่อน จะได้มีทั้งบนปีก ใต้ปีก และตัวอย่างในพิพิธภัณฑ์ */
const worth = (title) =>
  ["mhnt", "underside", "ventral", "close wing", "dorsal", "upperside", "open wing", "male"].reduce(
    (n, w) => n + (title.includes(w) ? 1 : 0),
    0,
  );

const table = [
  ...readFileSync(join(here, "SPECIES.md"), "utf8").matchAll(/^\| ([^|]+) \| `(\w+)` \| \*([^*]+)\* \|/gm),
].map(([, label, key, latin]) => ({ label, key, latin }));
const wanted = process.argv.slice(2);
for (const { label, key, latin } of table.filter((s) => !wanted.length || wanted.includes(s.key))) {
  const name = latin.split(" ")[1];
  const seen = new Map();
  for (const p of await photos(latin)) {
    const title = p.title.toLowerCase();
    // มีชนิดอื่นกับตัวหนอนปนมา ชื่อไฟล์ต้องมีชื่อชนิด
    if (
      title.includes(name) &&
      /^image\/(jpeg|png)$/.test(p.imageinfo?.[0]?.mime) &&
      !/larva|caterpillar|pupa|chrysalis|egg|distribution|map\.(png|svg)/.test(title)
    )
      seen.set(p.title, p);
  }
  // ไม่ได้ภาพเลยแปลว่าเว็บไม่ตอบ อย่าจดว่าเสร็จ
  if (!seen.size) {
    console.log(key, "ไม่ได้ภาพ ลองใหม่ภายหลัง");
    process.exitCode = 1;
    continue;
  }
  const folder = join(out, key);
  mkdirSync(folder, { recursive: true });
  const notes = [`# ${label} ${latin}`, "", `ภาพอ้างอิงไว้เทียบในเครื่อง กว้าง ${WIDE} ห้ามขึ้น git ห้ามนำไปใช้ในโมเดล`, ""];
  const old = join(folder, "ที่มา.md");
  const fresh = existsSync(old) && readFileSync(old, "utf8").includes(`กว้าง ${WIDE}`);
  let n = 0;
  for (const p of [...seen.values()].sort((a, b) => worth(b.title.toLowerCase()) - worth(a.title.toLowerCase()))) {
    if (n === MOST) break;
    const info = p.imageinfo[0];
    const file = `${String(n + 1).padStart(2, "0")}.${info.mime.endsWith("png") ? "png" : "jpg"}`;
    if (!fresh || !existsSync(join(folder, file))) {
      // บางไฟล์ค้างตลอด ข้ามไปใช้ภาพถัดไป ไม่งั้นชนิดที่เหลือไม่ได้โหลด
      const data = await get(info.thumburl, 2)
        .then((r) => r.arrayBuffer())
        .catch(() => null);
      if (!data) continue;
      writeFileSync(join(folder, file), Buffer.from(data));
      await rest(250);
    }
    n++;
    const m = info.extmetadata ?? {};
    notes.push(
      `- ${file} · ${plain(m.Artist?.value) || "ไม่ระบุผู้ถ่าย"} · ${plain(m.LicenseShortName?.value) || "ไม่ระบุสัญญา"} · ${info.descriptionurl}`,
    );
  }
  writeFileSync(join(folder, "ที่มา.md"), notes.join("\n") + "\n");
  console.log(key, n, "ภาพ");
}
