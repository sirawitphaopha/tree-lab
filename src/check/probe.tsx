import * as THREE from "three";
import { ANIMALS } from "../engine/types";
import type { TreeScene } from "../scene/TreeScene";

/** ค่าที่วัดจากจอหนึ่งภาพ */
export interface Reading {
  mean: number;
  spread: number;
  /** สัดส่วนจุดดำสนิทกับขาวล้วน */
  black: number;
  white: number;
}

/** ฉากมืดได้แค่ไหน กลางคืนหรือปิดไฟหมดยอมให้มืดกว่าปกติ */
export type Dark = "day" | "night" | "any";

/** วาดหนึ่งภาพแล้วอ่านสีจากการ์ดจอทันที */
export function read(s: TreeScene): Reading {
  s.draw(performance.now());
  const gl = s.renderer.getContext();
  const [w, h] = [gl.drawingBufferWidth, gl.drawingBufferHeight];
  const row = new Uint8Array(w * 4);
  let [n, sum, square, black, white] = [0, 0, 0, 0, 0];
  for (let i = 0; i < 40; i++) {
    gl.readPixels(0, Math.floor(((i + 0.5) / 40) * h), w, 1, gl.RGBA, gl.UNSIGNED_BYTE, row);
    for (let x = 0; x < w * 4; x += 12) {
      const v = (row[x]! + row[x + 1]! * 2 + row[x + 2]!) / 4;
      n++;
      sum += v;
      square += v * v;
      if (v < 2) black++;
      if (v > 252) white++;
    }
  }
  const mean = sum / n;
  return { mean, spread: Math.sqrt(Math.max(0, square / n - mean * mean)), black: black / n, white: white / n };
}

/** ตรวจภาพ การ์ดจอ รูปทรง และสัตว์ คืนรายการที่ผิด */
export function probe(s: TreeScene, dark: Dark): string[] {
  const bad: string[] = [];
  const r = read(s);
  const say = `สว่างเฉลี่ย ${r.mean.toFixed(0)} กระจาย ${r.spread.toFixed(0)} ดำ ${(r.black * 100).toFixed(0)}% ขาว ${(r.white * 100).toFixed(0)}%`;
  const floor = dark === "day" ? 22 : dark === "night" ? 5 : 0.4;
  if (!(r.mean > floor)) bad.push(`จอมืดเกินไป ${say}`);
  if (r.mean > 236 || r.white > 0.5) bad.push(`จอขาวจ้า ${say}`);
  if (!(r.spread > (dark === "any" ? 0.5 : 3))) bad.push(`จอเป็นสีเดียว ${say}`);
  if (dark === "day" && r.black > 0.35) bad.push(`มีพื้นที่ดำสนิทมาก ${say}`);
  const gl = s.renderer.getContext();
  const code = gl.getError();
  if (code) bad.push(`การ์ดจอแจ้งข้อผิดพลาด ${code}`);
  if (gl.isContextLost()) bad.push("การ์ดจอหลุด");
  return [...bad, ...shapes(s), ...creatures(s), ...page()];
}

/** ต้นไม้ต้องไม่หาย ไม่กระเด็น ไม่มีตัวเลขเพี้ยน */
function shapes(s: TreeScene): string[] {
  const bad: string[] = [];
  const wood = s.tree.getObjectByName("เนื้อไม้");
  if (wood instanceof THREE.Mesh) {
    const g = wood.geometry as THREE.BufferGeometry;
    if (!g.boundingBox) g.computeBoundingBox();
    const b = g.boundingBox!;
    const size = b.getSize(new THREE.Vector3());
    if (![size.x, size.y, size.z].every(Number.isFinite)) bad.push("ตำแหน่งของเนื้อไม้เป็นตัวเลขเพี้ยน");
    else if (size.y < 9 || size.y > 24 || Math.max(size.x, size.z) > 34)
      bad.push(`ขนาดต้นผิดปกติ กว้าง ${size.x.toFixed(1)} สูง ${size.y.toFixed(1)} ลึก ${size.z.toFixed(1)} เมตร`);
  } else bad.push("ไม่มีเนื้อไม้ในฉาก");
  s.scene.traverse((o) => {
    if (!(o instanceof THREE.Mesh) || o instanceof THREE.InstancedMesh || !o.visible) return;
    const ball = (o.geometry as THREE.BufferGeometry).boundingSphere;
    if (ball && !(ball.radius < 400)) bad.push(`ชิ้น ${o.name || o.parent?.name || o.type} กระเด็นหรือตัวเลขเพี้ยน`);
  });
  const c = s.camera.position;
  if (![c.x, c.y, c.z].every(Number.isFinite)) bad.push("ตำแหน่งกล้องเพี้ยน");
  else if (s.world.height(c.x, c.z) > c.y) bad.push("กล้องจมอยู่ใต้ดิน");
  return bad;
}

function creatures(s: TreeScene): string[] {
  const bad: string[] = [];
  // ฉากพื้นเรียบไม่มีสัตว์
  if (!s.world.restless || !s.world.animals.group.parent?.visible) return bad;
  for (const name of ANIMALS) {
    for (let i = 0; i < s.world.animals.count(name); i++) {
      const w = s.world.animals.where(name, i);
      if (!w) continue;
      if (![w.at.x, w.at.y, w.at.z, w.size].every(Number.isFinite)) bad.push(`${name} ตัวที่ ${i} ตำแหน่งเพี้ยน`);
      else if (Math.hypot(w.at.x, w.at.z) > 40 || w.at.y < -4 || w.at.y > 22 || w.size > 3)
        bad.push(`${name} ตัวที่ ${i} หลุดออกนอกป่า`);
      else if (
        ["deer", "rabbit", "hedgehog"].includes(name) &&
        w.size > 0.1 &&
        Math.abs(w.at.y - s.world.walkable(w.at.x, w.at.z)) > 0.45
      )
        bad.push(`${name} ตัวที่ ${i} ลอยหรือจมดิน`);
    }
  }
  return bad;
}

/** หน้าจอไม่ล้น ตัวหนังสือไม่โดนตัด ไม่มีค่าว่างหลุดออกมา */
export function page(): string[] {
  const bad: string[] = [];
  const root = document.documentElement;
  if (root.scrollWidth > innerWidth + 1) bad.push(`หน้าเว็บล้นข้าง ${root.scrollWidth} จากจอ ${innerWidth}`);
  const text = document.body.innerText;
  const junk = /NaN|undefined|\[object|Infinity/.exec(text);
  if (junk) bad.push(`มีคำว่า ${junk[0]} หลุดบนจอ`);
  for (const el of document.querySelectorAll<HTMLElement>("aside label, aside button, main button")) {
    if (el.offsetParent && el.scrollWidth > el.clientWidth + 2) bad.push(`ข้อความล้นกรอบ ${el.innerText.slice(0, 30)}`);
  }
  return bad;
}

/** ภาพเดียวกันทุกครั้งที่เรียกด้วยเวลาเดิม ใช้เทียบว่าแถบมีผลกับจอจริงไหม */
export function still(s: TreeScene, at: number): Uint8Array {
  s.draw(at);
  const gl = s.renderer.getContext();
  const [w, h] = [gl.drawingBufferWidth, gl.drawingBufferHeight];
  const all = new Uint8Array(w * h * 4);
  gl.readPixels(0, 0, w, h, gl.RGBA, gl.UNSIGNED_BYTE, all);
  return all;
}

/** จำนวนจุดที่สีต่างกันจนตาเห็น */
export function changedPixels(a: Uint8Array, b: Uint8Array): number {
  if (a.length !== b.length) return Infinity;
  let n = 0;
  for (let i = 0; i < a.length; i += 4)
    if (Math.abs(a[i]! - b[i]!) + Math.abs(a[i + 1]! - b[i + 1]!) + Math.abs(a[i + 2]! - b[i + 2]!) > 18) n++;
  return n;
}
