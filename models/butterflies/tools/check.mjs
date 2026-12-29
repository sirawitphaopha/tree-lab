// เช็กว่าไฟล์โมเดลครบไม่ขาด ไดรฟ์เต็มตอนปั้นแล้วไฟล์อาจยาวถูกแต่ข้างในว่าง
// node tools/check.mjs
import { readdirSync, readFileSync } from "node:fs";
import { inflateSync } from "node:zlib";

const DIR = new URL("../../../public/models/", import.meta.url);

/** คืนเหตุผลที่เสีย หรือ null */
function fault(b) {
  if (b.length < 28 || b.toString("latin1", 0, 4) !== "glTF" || b.readUInt32LE(8) !== b.length) return "ความยาวไม่ตรง";
  const size = b.readUInt32LE(12);
  const doc = JSON.parse(b.toString("utf8", 20, 20 + size));
  const bin = b.subarray(28 + size);
  const names = new Set((doc.nodes ?? []).map((n) => n.name));
  for (const part of ["body", "fore-L", "fore-R", "hind-L", "hind-R", "legs", "legs-up"])
    if (!names.has(part)) return `ไม่มีชิ้น ${part}`;
  for (const n of doc.nodes) if (n.mesh !== undefined && !doc.meshes?.[n.mesh]) return `ชิ้น ${n.name} ไม่มีทรง`;
  for (const v of doc.bufferViews)
    if (
      (v.byteOffset ?? 0) + v.byteLength > bin.length ||
      !bin
        .subarray(v.byteOffset ?? 0)
        .subarray(0, v.byteLength)
        .some((x) => x)
    )
      return "ข้อมูลทรงว่างหรือขาด";
  for (const image of doc.images ?? []) {
    const v = doc.bufferViews[image.bufferView];
    const p = bin.subarray(v.byteOffset ?? 0, (v.byteOffset ?? 0) + v.byteLength);
    if (image.mimeType !== "image/png") continue;
    const data = [];
    let last = "";
    for (let i = 8; i + 8 <= p.length && last !== "IEND"; i += p.readUInt32BE(i) + 12) {
      last = p.toString("latin1", i + 4, i + 8);
      if (last === "IDAT") data.push(p.subarray(i + 8, i + 8 + p.readUInt32BE(i)));
    }
    if (last !== "IEND") return "ภาพลายปีกขาด";
    inflateSync(Buffer.concat(data));
  }
  return doc.images?.length ? null : "ไม่มีภาพลายปีก";
}

let bad = 0;
const files = readdirSync(DIR).filter((f) => f.endsWith(".glb"));
for (const f of files) {
  let why;
  try {
    why = fault(readFileSync(new URL(f, DIR)));
  } catch (e) {
    why = e.message;
  }
  if (why) console.log("เสีย", f, why, ++bad);
}
console.log(`ตรวจ ${files.length} ไฟล์ เสีย ${bad}`);
process.exitCode = bad ? 1 : 0;
