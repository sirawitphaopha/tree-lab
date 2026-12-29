import * as THREE from "three";
import type { LifeSim } from "../engine/life";
import type { Air } from "./air";
import { DOT_FRAGMENT, DOT_VERTEX, WING_FRAGMENT, WING_VERTEX } from "./critterPaint";

/** ตำแหน่งแมลงที่ต้องวาด มาจากทั้งฝูงหรือตัวเดียวก็ได้ */
type Bugs = Pick<LifeSim, "winged" | "dots">;

/** วาดแมลงและนกตามตำแหน่งที่ Rust คิดให้ */
export class Critters {
  readonly group = new THREE.Group();
  private wings: THREE.Mesh<THREE.InstancedBufferGeometry, THREE.ShaderMaterial>;
  private dots: THREE.Points<THREE.BufferGeometry, THREE.ShaderMaterial>;
  private body: THREE.InstancedInterleavedBuffer;
  private specks: THREE.InterleavedBuffer;

  constructor(sheet: THREE.Texture, air: Air, life: Bugs) {
    const [w, d] = [life.winged(), life.dots()];
    this.body = new THREE.InstancedInterleavedBuffer(new Float32Array(w.length), 10, 1);
    this.specks = new THREE.InterleavedBuffer(new Float32Array(d.length), 6);
    this.body.setUsage(THREE.DynamicDrawUsage);
    this.specks.setUsage(THREE.DynamicDrawUsage);
    this.wings = this.makeWings(sheet, air, w.length / 10);
    this.dots = this.makeDots(air);
    this.group.add(this.wings, this.dots);
  }

  update(life: Bugs) {
    (this.body.array as Float32Array).set(life.winged());
    (this.specks.array as Float32Array).set(life.dots());
    this.body.needsUpdate = true;
    this.specks.needsUpdate = true;
  }

  private makeWings(sheet: THREE.Texture, air: Air, count: number) {
    // ปีกสองข้างกับลำตัวแผ่นไขว้ part บอกว่าเป็นชิ้นไหน
    const at: number[] = [];
    const part: number[] = [];
    const index: number[] = [];
    const quad = (p: number, c: [number, number][]) => {
      const base = part.length;
      for (const [x, y] of c) {
        at.push(x, y, 0);
        part.push(p);
      }
      index.push(base, base + 1, base + 2, base + 1, base + 3, base + 2);
    };
    const square: [number, number][] = [
      [0, 0],
      [1, 0],
      [0, 1],
      [1, 1],
    ];
    quad(1, square);
    quad(-1, square);
    quad(2, square);
    quad(3, square);
    const g = new THREE.InstancedBufferGeometry();
    g.setAttribute("position", new THREE.BufferAttribute(new Float32Array(at), 3));
    g.setAttribute("part", new THREE.BufferAttribute(new Float32Array(part), 1));
    g.setIndex(index);
    g.setAttribute("spot", new THREE.InterleavedBufferAttribute(this.body, 3, 0));
    g.setAttribute("pose", new THREE.InterleavedBufferAttribute(this.body, 3, 3));
    g.setAttribute("shape", new THREE.InterleavedBufferAttribute(this.body, 4, 6));
    g.instanceCount = count;
    const m = new THREE.ShaderMaterial({
      uniforms: THREE.UniformsUtils.clone(THREE.UniformsLib.fog),
      fog: true,
      side: THREE.DoubleSide,
      transparent: true,
      vertexShader: WING_VERTEX,
      fragmentShader: WING_FRAGMENT,
    });
    Object.assign(m.uniforms, {
      sheet: { value: sheet },
      ambient: air.ambient,
      glow: air.glow,
      airTime: air.time,
      airMist: air.mist,
      airSun: air.toSun,
      airGlow: air.glow,
    });
    const mesh = new THREE.Mesh(g, m);
    mesh.frustumCulled = false;
    mesh.renderOrder = 5;
    return mesh;
  }

  private makeDots(air: Air) {
    const g = new THREE.BufferGeometry();
    g.setAttribute("position", new THREE.InterleavedBufferAttribute(this.specks, 3, 0));
    g.setAttribute("info", new THREE.InterleavedBufferAttribute(this.specks, 3, 3));
    const m = new THREE.ShaderMaterial({
      uniforms: { ambient: air.ambient, glow: air.glow, screen: { value: 1000 }, most: { value: 90 } },
      transparent: true,
      depthWrite: false,
      vertexShader: DOT_VERTEX,
      fragmentShader: DOT_FRAGMENT,
    });
    const points = new THREE.Points(g, m);
    points.frustumCulled = false;
    points.renderOrder = 8;
    return points;
  }

  /** ความสูงจอเป็นจุดภาพ คูณระยะโฟกัส ให้แมลงมีขนาดจริงไม่ว่าจอใหญ่แค่ไหน most คือจุดหนึ่งใหญ่สุดกี่จุดภาพ */
  setScreen(pixels: number, fov: number, most = 90) {
    this.dots.material.uniforms.most!.value = most;
    this.dots.material.uniforms.screen!.value = pixels / (2 * Math.tan((fov * Math.PI) / 360));
  }

  dispose() {
    this.wings.geometry.dispose();
    this.wings.material.dispose();
    this.dots.geometry.dispose();
    this.dots.material.dispose();
  }
}
