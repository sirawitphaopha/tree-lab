import * as THREE from "three";
import type { OrbitControls } from "three/examples/jsm/controls/OrbitControls.js";
import type { Animal } from "../engine/types";
import type { World } from "./world";

interface Shot {
  /** กล้องห่างกี่เมตร มองที่ความสูงไหนของตัว และอยู่เหนือตัวเป็นกี่เท่าของระยะ */
  far: number;
  high: number;
  above: number;
  /** รัศมีที่ใบไม้ต้องหลบให้เห็นตัว */
  wide: number;
}
const SHOTS: Record<Animal, Shot> = {
  deer: { far: 3.6, high: 0.85, above: 0.24, wide: 1 },
  rabbit: { far: 1.25, high: 0.17, above: 0.62, wide: 0.34 },
  hedgehog: { far: 0.85, high: 0.08, above: 0.75, wide: 0.2 },
  squirrel: { far: 1, high: 0.1, above: 0.1, wide: 0.24 },
  bird: { far: 0.85, high: 0.1, above: 0.28, wide: 0.17 },
};

/** กล้องตามสัตว์ เลื่อนไปพร้อมตัวมัน ผู้ใช้ยังหมุนรอบตัวได้ */
export class Follow {
  private prey: { name: Animal; i: number; at: THREE.Vector3 } | null = null;

  constructor(
    private world: World,
    private camera: THREE.Camera,
    private controls: OrbitControls,
  ) {}

  /** กดซ้ำเปลี่ยนเป็นตัวถัดไป คืน false ถ้าไม่มีตัวให้ตาม */
  start(name: Animal): boolean {
    const herd = this.world.animals;
    const n = herd.count(name);
    const from = this.prey?.name === name ? this.prey.i + 1 : 0;
    for (let k = 0; k < n; k++) {
      const i = (from + k) % n;
      const w = herd.where(name, i);
      if (!w || w.size < 0.2) continue;
      const { far, high, above } = SHOTS[name];
      const aim = w.at.clone().setY(w.at.y + high * w.size);
      const side = new THREE.Vector3(w.ahead.z, 0, -w.ahead.x).normalize();
      // กระรอกมองจากด้านหลังตัวออกมา นกมองจากนอกต้นเข้าหาต้น สัตว์บนพื้นมองเฉียงหน้า
      const eye = side.clone();
      if (name === "squirrel") eye.multiplyScalar(0.55).addScaledVector(w.up, 0.9);
      else if (name === "bird") eye.multiplyScalar(0.5).add(new THREE.Vector3(w.at.x, 0, w.at.z).normalize());
      else eye.multiplyScalar(0.8).addScaledVector(w.ahead, 0.6);
      this.camera.position.copy(aim).addScaledVector(eye.normalize(), far);
      this.camera.position.y += far * above;
      this.controls.target.copy(aim);
      this.prey = { name, i, at: w.at };
      return true;
    }
    return false;
  }

  stop() {
    this.prey = null;
  }

  step(dt: number) {
    const p = this.prey;
    const w = p && this.world.animals.where(p.name, p.i);
    const clear = this.world.air.clear.value;
    if (!p || !w) {
      clear.w = 0;
      return;
    }
    const go = w.at.sub(p.at).multiplyScalar(Math.min(1, dt * 7));
    p.at.add(go);
    this.camera.position.add(go);
    this.controls.target.add(go);
    const t = this.controls.target;
    clear.set(t.x, t.y, t.z, SHOTS[p.name].wide * w.size);
  }
}
