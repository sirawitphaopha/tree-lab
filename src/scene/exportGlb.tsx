import * as THREE from "three";

/** ไฟล์ .glb ของต้นไม้ต้นเดียว ไม่มีพื้น แสง หรือฉากหลัง */
export async function treeToGlb(tree: THREE.Object3D): Promise<ArrayBuffer> {
  const copy = tree.clone(true);
  copy.traverse((o) => {
    if (o instanceof THREE.Mesh && o.material.side === THREE.DoubleSide) twoFaced(o);
  });
  return write(copy);
}

/** ไฟล์ .glb ของชิ้นเดียว สัตว์มีกระดูกติดไปด้วย คัดลอกแล้วกระดูกหลุดจึงส่งตัวจริงไปเลย */
export function pieceToGlb(piece: THREE.Object3D): Promise<ArrayBuffer> {
  return piece instanceof THREE.SkinnedMesh ? write(new THREE.Group().add(piece)) : treeToGlb(piece);
}

async function write(o: THREE.Object3D): Promise<ArrayBuffer> {
  const { GLTFExporter } = await import("three/examples/jsm/exporters/GLTFExporter.js");
  const out = await new GLTFExporter().parseAsync(o, { binary: true, onlyVisible: true, maxTextureSize: 4096 });
  if (!(out instanceof ArrayBuffer)) throw new Error("ตัวส่งออกไม่ได้คืนไฟล์ .glb");
  return out;
}

/**
 * แผ่นใบหน้าเดียวซ้ำกลับด้านอีกชุด แทนการบอกว่าเห็นได้สองหน้า
 *
 * โปรแกรมทั่วไปกลับทิศแสงของวัสดุสองหน้าเมื่อเห็นจากด้านหลัง ใบครึ่งหนึ่งจะมืด
 */
function twoFaced(mesh: THREE.Mesh<THREE.BufferGeometry, THREE.MeshStandardMaterial>) {
  const front = mesh.geometry.index;
  if (!front) return;
  const n = front.count;
  const both = new Uint32Array(n * 2);
  both.set(front.array);
  for (let i = 0; i < n; i += 3) {
    both[n + i] = front.getX(i);
    both[n + i + 1] = front.getX(i + 2);
    both[n + i + 2] = front.getX(i + 1);
  }
  const g = new THREE.BufferGeometry();
  for (const [name, a] of Object.entries(mesh.geometry.attributes))
    g.setAttribute(name, name === "uv" ? onSheet(a) : a);
  g.setIndex(new THREE.BufferAttribute(both, 1));
  const { map, alphaTest, vertexColors, name } = mesh.material;
  mesh.geometry = g;
  mesh.material = new THREE.MeshStandardMaterial({ map, alphaTest, vertexColors, name, roughness: 0.95, metalness: 0 });
}

/** ใบเขียวทั้งปีเลื่อนพิกัดไปสองหน่วยเป็นเครื่องหมายให้เชเดอร์ ในไฟล์ต้องอยู่บนแผ่นภาพจริง */
function onSheet(uv: THREE.BufferAttribute | THREE.InterleavedBufferAttribute) {
  const out = new Float32Array(uv.count * 2);
  for (let i = 0; i < uv.count; i++) {
    const u = uv.getX(i);
    out.set([u >= 2 ? u - 2 : u, uv.getY(i)], i * 2);
  }
  return new THREE.BufferAttribute(out, 2);
}

export function saveFile(data: BlobPart, name: string, type: string) {
  const url = URL.createObjectURL(new Blob([data], { type }));
  const a = document.createElement("a");
  a.href = url;
  a.download = name;
  a.click();
  setTimeout(() => URL.revokeObjectURL(url), 10_000);
}
