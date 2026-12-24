import * as THREE from "three";

/** เส้นฟ้าผ่าในท้องฟ้าไกล ๆ แตกแขนงสุ่มใหม่ทุกครั้ง */
export class Bolt {
  readonly mesh: THREE.Mesh<THREE.BufferGeometry, THREE.MeshBasicMaterial>;
  private lit = false;

  constructor() {
    const m = new THREE.MeshBasicMaterial({
      color: new THREE.Color(5, 5.6, 7),
      transparent: true,
      blending: THREE.AdditiveBlending,
      depthWrite: false,
      side: THREE.DoubleSide,
      fog: false,
    });
    this.mesh = new THREE.Mesh(new THREE.BufferGeometry(), m);
    this.mesh.frustumCulled = false;
    this.mesh.visible = false;
  }

  /** power คือความสว่างของฟ้าแลบตอนนี้ */
  show(power: number, camera: THREE.Camera) {
    if (power > 0.6 && !this.lit) this.strike(camera);
    this.lit = power > 0.25;
    this.mesh.visible = power > 0.06;
    this.mesh.material.opacity = Math.min(1, power * 1.2);
  }

  private strike(camera: THREE.Camera) {
    const ahead = camera.getWorldDirection(new THREE.Vector3()).setY(0).normalize();
    ahead.applyAxisAngle(new THREE.Vector3(0, 1, 0), (Math.random() - 0.5) * 1.1);
    const side = new THREE.Vector3(-ahead.z, 0, ahead.x);
    const start = camera.position.clone().addScaledVector(ahead, 95).setY(62);
    const at: number[] = [];
    const index: number[] = [];
    const branch = (from: THREE.Vector3, wide: number, steps: number, lean: number) => {
      let p = from.clone();
      for (let i = 0; i < steps; i++) {
        const q = p.clone().addScaledVector(side, (Math.random() - 0.5) * 7 + lean);
        q.y -= 3 + Math.random() * 3;
        const w = wide * (1 - (0.6 * i) / steps);
        const n = at.length / 3;
        for (const [v, k] of [
          [p, -w],
          [p, w],
          [q, -w],
          [q, w],
        ] as const) {
          const e = v.clone().addScaledVector(side, k);
          at.push(e.x, e.y, e.z);
        }
        index.push(n, n + 1, n + 2, n + 1, n + 3, n + 2);
        if (wide > 0.1 && Math.random() < 0.34)
          branch(q, wide * 0.45, 3 + Math.floor(Math.random() * 4), (Math.random() - 0.5) * 6);
        p = q;
        if (p.y < 4) break;
      }
    };
    branch(start, 0.2, 14, 0);
    this.mesh.geometry.dispose();
    this.mesh.geometry = new THREE.BufferGeometry();
    this.mesh.geometry.setAttribute("position", new THREE.Float32BufferAttribute(at, 3));
    this.mesh.geometry.setIndex(index);
  }
}
