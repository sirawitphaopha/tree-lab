import * as THREE from "three";
import type { LifeSim } from "../engine/life";
import { ANIMALS, type Animal, type ZooData } from "../engine/types";
import type { Air } from "./air";
import { furMaterial, toGeometry } from "./materials";

/** สีย้อมนกแต่ละพันธุ์ สองตัวแรกเป็นคู่ที่เลี้ยงไข่จึงสีเดียวกัน */
export const PLUMAGE = ["#8fb4e6", "#8fb4e6", "#e6a95a", "#9ed0a0", "#d98a7a", "#d8d3c4", "#7fb7c9", "#c9b06a"];

/** ฝูงหนึ่งชนิด วาดครั้งเดียวทั้งฝูง */
interface Herd {
  name: Animal;
  mesh: THREE.InstancedMesh<THREE.BufferGeometry, THREE.MeshStandardMaterial>;
  poses: THREE.DataTexture;
  /** จำนวนตัวเลขต่อหนึ่งตัว */
  each: number;
}

const MOST = 32;

/** วาดสัตว์ทุกตัวตามท่าที่ Rust คิดให้ ผิวผืนเดียวยืดตามข้อต่อบนการ์ดจอ */
export class Animals {
  readonly group = new THREE.Group();
  private herds: Herd[];
  private shades: THREE.InstancedMesh<THREE.PlaneGeometry, THREE.MeshBasicMaterial>;
  private spot = new THREE.Matrix4();

  constructor(zoo: ZooData, air: Air) {
    this.herds = zoo.zoo.map(({ skin, joints }, kind) => {
      const poses = new THREE.DataTexture(
        new Float32Array(joints * 16 * MOST),
        joints * 4,
        MOST,
        THREE.RGBAFormat,
        THREE.FloatType,
      );
      const mesh = new THREE.InstancedMesh(toGeometry(skin), furMaterial(air, poses), MOST);
      mesh.count = 0;
      mesh.frustumCulled = false;
      mesh.receiveShadow = true;
      const name = ANIMALS[kind]!;
      const c = new THREE.Color();
      for (let i = 0; i < MOST; i++) {
        mesh.setMatrixAt(i, this.spot.identity());
        mesh.setColorAt(
          i,
          name === "bird" ? c.set(PLUMAGE[i % PLUMAGE.length]!) : c.setScalar(0.86 + 0.28 * ((i * 0.618) % 1)),
        );
      }
      this.group.add(mesh);
      return { name, mesh, poses, each: joints * 16 };
    });
    this.shades = this.makeShades();
    this.group.add(this.shades);
  }

  update(life: LifeSim, air: Air) {
    this.herds.forEach((h, kind) => {
      const all = life.animals(kind);
      // ตัวที่ซ่อนอยู่ท้ายแถวเสมอ ไม่ต้องส่งไปวาด
      let shown = Math.min(MOST, all.length / h.each);
      while (shown > 0 && Math.hypot(...all.subarray((shown - 1) * h.each + 8, (shown - 1) * h.each + 11)) < 0.02)
        shown--;
      h.mesh.count = shown;
      h.mesh.visible = shown > 0;
      if (!shown) return;
      (h.poses.image.data as Float32Array).set(all.subarray(0, shown * h.each));
      h.poses.needsUpdate = true;
    });
    const s = life.shades();
    this.shades.count = s.length / 4;
    for (let i = 0; i < this.shades.count; i++) {
      const r = s[i * 4 + 3]!;
      this.spot.makeScale(r, 1, r).setPosition(s[i * 4]!, s[i * 4 + 1]! + 0.018, s[i * 4 + 2]!);
      this.shades.setMatrixAt(i, this.spot);
    }
    this.shades.instanceMatrix.needsUpdate = true;
    // แดดจ้าเงาเข้ม ฟ้าครึ้มเงาจาง
    this.shades.material.opacity = 0.34 + 0.3 * Math.min(1, air.glow.value.g);
  }

  /** ตำแหน่งกับทิศหน้าของสัตว์ตัวที่ i กล้องใช้ตาม */
  where(name: Animal, i: number): { at: THREE.Vector3; ahead: THREE.Vector3; up: THREE.Vector3; size: number } | null {
    const h = this.herds.find((x) => x.name === name);
    if (!h || i >= h.mesh.count) return null;
    // ข้อแรกคือลำตัว
    this.spot.fromArray(h.poses.image.data as Float32Array, i * h.each);
    const ahead = new THREE.Vector3().setFromMatrixColumn(this.spot, 2);
    const up = new THREE.Vector3().setFromMatrixColumn(this.spot, 1).normalize();
    const size = ahead.length();
    return { at: new THREE.Vector3().setFromMatrixPosition(this.spot), ahead: ahead.normalize(), up, size };
  }

  count(name: Animal) {
    return this.herds.find((h) => h.name === name)?.mesh.count ?? 0;
  }

  /** เงากลมจางใต้ตัว เงาจริงคิดไม่ทุกเฟรมจึงตามตัวที่เดินไม่ทัน */
  private makeShades() {
    const c = document.createElement("canvas");
    c.width = c.height = 64;
    const g = c.getContext("2d");
    if (g) {
      const fade = g.createRadialGradient(32, 32, 2, 32, 32, 32);
      fade.addColorStop(0, "rgb(0 0 0 / 1)");
      fade.addColorStop(0.45, "rgb(0 0 0 / .62)");
      fade.addColorStop(1, "rgb(0 0 0 / 0)");
      g.fillStyle = fade;
      g.fillRect(0, 0, 64, 64);
    }
    const plane = new THREE.PlaneGeometry(2, 2).rotateX(-Math.PI / 2) as THREE.PlaneGeometry;
    const m = new THREE.MeshBasicMaterial({
      map: new THREE.CanvasTexture(c),
      color: "#000000",
      transparent: true,
      depthWrite: false,
      polygonOffset: true,
      polygonOffsetFactor: -3,
      fog: false,
    });
    const mesh = new THREE.InstancedMesh(plane, m, 80);
    mesh.count = 0;
    mesh.frustumCulled = false;
    mesh.renderOrder = 2;
    return mesh;
  }

  dispose() {
    for (const h of this.herds) {
      h.mesh.geometry.dispose();
      h.mesh.material.dispose();
      h.poses.dispose();
    }
    this.shades.geometry.dispose();
    this.shades.material.map?.dispose();
    this.shades.material.dispose();
  }
}
