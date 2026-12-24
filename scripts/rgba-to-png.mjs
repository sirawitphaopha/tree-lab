// แปลงข้อมูลภาพดิบเป็น .png  วิธีใช้ node scripts/rgba-to-png.mjs ไฟล์.rgba กว้าง
import { readFileSync, writeFileSync } from "node:fs";
import { crc32, deflateSync } from "node:zlib";

const [file, w] = [process.argv[2], Number(process.argv[3])];
const px = readFileSync(file);
const h = px.length / 4 / w;
const rows = Buffer.alloc((w * 4 + 1) * h);
for (let y = 0; y < h; y++) px.copy(rows, y * (w * 4 + 1) + 1, y * w * 4, (y + 1) * w * 4);
const chunk = (name, data) => {
  const body = Buffer.concat([Buffer.from(name), data]);
  const out = Buffer.alloc(body.length + 8);
  out.writeUInt32BE(data.length, 0);
  body.copy(out, 4);
  out.writeUInt32BE(crc32(body), body.length + 4);
  return out;
};
const head = Buffer.alloc(13);
head.writeUInt32BE(w, 0);
head.writeUInt32BE(h, 4);
head.set([8, 6, 0, 0, 0], 8);
writeFileSync(
  file.replace(/\.rgba$/, ".png"),
  Buffer.concat([
    Buffer.from("89504e470d0a1a0a", "hex"),
    chunk("IHDR", head),
    chunk("IDAT", deflateSync(rows)),
    chunk("IEND", Buffer.alloc(0)),
  ]),
);
