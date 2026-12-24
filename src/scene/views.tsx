import * as THREE from "three";
import type { OrbitControls } from "three/examples/jsm/controls/OrbitControls.js";

export type ViewName = "photo" | "right" | "back" | "left" | "bark" | "under" | "nest" | "floor" | "sky";

const PHOTO_ASPECT = 1.5;

/** กล้องของภาพต้นฉบับและมุมสำเร็จรูป เลื่อนไปหาทีละน้อย ไม่กระโดด */
export class Views {
  private spots: Record<ViewName, { eye: THREE.Vector3; aim: THREE.Vector3 }>;
  private fov: number;
  private trip: { from: [THREE.Vector3, THREE.Vector3]; to: [THREE.Vector3, THREE.Vector3]; at: number } | null = null;

  constructor(
    private camera: THREE.PerspectiveCamera,
    private controls: OrbitControls,
    shot: number[],
  ) {
    const [x = 0, y = 0, z = 0, pitch = 0, fov = 46] = shot;
    this.fov = fov;
    const v = (a: number, b: number, c: number) => new THREE.Vector3(a, b, c);
    const ring = (deg: number) => {
      const a = THREE.MathUtils.degToRad(deg);
      return { eye: v(Math.sin(a) * 23, 2.2, Math.cos(a) * 23), aim: v(0, 5.6, 0) };
    };
    this.spots = {
      photo: { eye: v(x, y, z), aim: v(x, y + Math.tan(pitch) * z, 0) },
      right: ring(90),
      back: ring(180),
      left: ring(-90),
      bark: { eye: v(0.9, 2.1, 4.1), aim: v(0.05, 2.3, 0) },
      under: { eye: v(1.5, 1.2, 5.2), aim: v(-0.2, 7.2, -0.6) },
      nest: { eye: v(1.7, 3.7, 1.4), aim: v(1.1, 3.2, 0.6) },
      floor: { eye: v(-4.6, 0.85, 9.6), aim: v(-3.4, 0.35, 5.6) },
      sky: { eye: v(-9.5, 1.5, 17.5), aim: v(-3.2, 9.5, 1.5) },
    };
  }

  /** รังย้ายตามทรงกิ่ง กล้องมองลงไปเห็นไข่ */
  setNest([x = 0, y = 0, z = 0]: number[]) {
    this.spots.nest.eye.set(x + 0.36, y + 0.46, z + 0.52);
    this.spots.nest.aim.set(x, y - 0.03, z);
  }

  /** มุมมองแนวตั้งที่ทำให้ภาพต้นฉบับทั้งใบพอดีกรอบ ไม่ว่าจอกว้างแค่ไหน */
  fit(aspect: number) {
    const half = Math.tan(THREE.MathUtils.degToRad(this.fov / 2));
    const k = Math.max(1, PHOTO_ASPECT / aspect);
    this.camera.fov = THREE.MathUtils.radToDeg(2 * Math.atan(half * k));
    this.camera.aspect = aspect;
    this.camera.updateProjectionMatrix();
  }

  jump(name: ViewName) {
    this.trip = null;
    this.camera.position.copy(this.spots[name].eye);
    this.controls.target.copy(this.spots[name].aim);
    this.controls.update();
  }

  go(name: ViewName) {
    if (matchMedia("(prefers-reduced-motion: reduce)").matches) return this.jump(name);
    const { eye, aim } = this.spots[name];
    this.trip = {
      from: [this.camera.position.clone(), this.controls.target.clone()],
      to: [eye, aim],
      at: performance.now(),
    };
  }

  cancel() {
    this.trip = null;
  }

  /** คืน true ระหว่างที่กล้องยังเดินทางอยู่ */
  step(now: number): boolean {
    const t = this.trip;
    if (!t) return false;
    const k = Math.min(1, Math.max(0, (now - t.at) / 1100));
    const e = k * k * (3 - 2 * k);
    const aim = t.from[1].clone().lerp(t.to[1], e);
    // เดินอ้อมรอบต้นไม้ ไม่ทะลุลำต้น
    const a = new THREE.Cylindrical().setFromVector3(t.from[0].clone().sub(t.from[1]));
    const b = new THREE.Cylindrical().setFromVector3(t.to[0].clone().sub(t.to[1]));
    let turn = b.theta - a.theta;
    if (turn > Math.PI) turn -= Math.PI * 2;
    if (turn < -Math.PI) turn += Math.PI * 2;
    const now3 = new THREE.Vector3().setFromCylindrical(
      new THREE.Cylindrical(a.radius + (b.radius - a.radius) * e, a.theta + turn * e, a.y + (b.y - a.y) * e),
    );
    this.camera.position.copy(aim).add(now3);
    this.controls.target.copy(aim);
    if (k >= 1) this.trip = null;
    return true;
  }
}
