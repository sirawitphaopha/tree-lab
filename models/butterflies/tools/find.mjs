// หาและโหลดภาพตัวอย่างจาก Wikimedia Commons ทีละภาพ ใช้ตอน refs.mjs ได้ภาพไม่ชัดพอจะลอก
// node tools/find.mjs list "Papilio machaon MHNT"            ชื่อไฟล์ที่ขึ้นต้นแบบนี้
// node tools/find.mjs take ผล.jpg "Papilio machaon ....jpg"   โหลดภาพกว้าง 1920
import { writeFileSync } from "node:fs";

const HEAD = { "User-Agent": "butterfly-reference-fetcher/1.0" };
const rest = (ms) => new Promise((r) => setTimeout(r, ms));

async function ask(how) {
  const q = new URLSearchParams({ action: "query", format: "json", ...how });
  for (let i = 0; i < 6; i++) {
    const text = await (await fetch(`https://commons.wikimedia.org/w/api.php?${q}`, { headers: HEAD })).text();
    // เว็บแน่นตอบเป็นข้อความธรรมดา ไม่ใช่ JSON
    if (text.startsWith("{") && !text.startsWith('{"error"')) return JSON.parse(text).query ?? {};
    await rest(4000 * (i + 1));
  }
  throw new Error("เว็บไม่ตอบ ลองใหม่ภายหลัง");
}

const [what, first, second] = process.argv.slice(2);
if (what === "list") {
  const { allimages = [] } = await ask({ list: "allimages", aiprefix: first, ailimit: "200" });
  console.log(allimages.map((x) => x.name.replaceAll("_", " ")).join("\n") || "ไม่เจอ");
} else if (what === "take") {
  const { pages = {} } = await ask({
    prop: "imageinfo",
    iiprop: "url|size",
    iiurlwidth: "1920",
    titles: `File:${second}`,
  });
  const info = Object.values(pages)[0]?.imageinfo?.[0];
  if (!info) throw new Error("ไม่มีภาพชื่อนี้");
  const r = await fetch(info.thumburl, { headers: HEAD, signal: AbortSignal.timeout(30_000) });
  if (!r.ok) throw new Error(`โหลดไม่ได้ ${r.status}`);
  writeFileSync(first, Buffer.from(await r.arrayBuffer()));
  console.log("ได้", first, info.width, info.height);
} else console.log("ใช้ list หรือ take");
