import * as THREE from "three";
import { OrbitControls } from "three/examples/jsm/controls/OrbitControls.js";
import type { Piece } from "../ui/items";
import { newAir } from "./air";
import { daylight } from "./daylight";
import { ModelShop, type Model } from "./models";
import type { TreeScene } from "./TreeScene";

const FOV = 26;
/** พื้นหลังให้เลือก dim คือสีตัวหนังสือที่อ่านออกบนพื้นนั้น */
export const BACKS = {
  mist: { label: "ฟ้าหมอก", color: "#a9bcc4", dim: "#33424a" },
  cream: { label: "ครีม", color: "#e8dfca", dim: "#5a4f38" },
  forest: { label: "เขียวเข้ม", color: "#2b3420", dim: "#b3b79c" },
  night: { label: "ดำ", color: "#0d0f0b", dim: "#b3b79c" },
} as const;
export type Back = keyof typeof BACKS;
/** ผีเสื้อมีทั้งตัวดำกับตัวขาว ฟ้าหมอกอยู่กลางจึงเด่นทั้งคู่ ของอื่นใช้เขียวเดิม */
export const FIRST_BACK = { insect: "mist", rest: "forest" } as const satisfies Record<string, Back>;
export const backOf = (p: Piece) => (p.source.from === "file" ? "insect" : "rest");

/** ภาพเล็กในรายชื่อ กว้างกี่จุด */
const THUMB = 176;

export interface StandLook {
  /** ทิศแสง องศา */
  turn: number;
  bright: number;
  spin: boolean;
  base: boolean;
  back: Back;
}

/** แท่นหมุนวางของทีละชิ้น มีแสงกับกล้องของตัวเอง ป่าใหญ่พักระหว่างนี้ */
export class Stand {
  private renderer: THREE.WebGLRenderer;
  private scene = new THREE.Scene();
  private back = new THREE.Color(BACKS.forest.color);
  private camera = new THREE.PerspectiveCamera(FOV, 1, 0.01, 200);
  private controls: OrbitControls;
  private air = newAir();
  private sun = new THREE.DirectionalLight("#fff3dc", 1);
  private dome = new THREE.HemisphereLight("#e6ecd8", "#6d6a52", 1);
  private plate = makePlate();
  private shop: ModelShop;
  model: Model | null = null;
  private act = 0;
  private aloft = false;
  private look: StandLook = { turn: 70, bright: 1, spin: false, base: true, back: "forest" };
  private frame = 0;
  private dirty = true;
  private last = 0;
  private clock = 0;
  private asked = 0;
  private gone = false;
  private watch: ResizeObserver;

  constructor(
    private canvas: HTMLCanvasElement,
    from: TreeScene,
  ) {
    const r = (this.renderer = new THREE.WebGLRenderer({ canvas, antialias: true }));
    r.setPixelRatio(Math.min(devicePixelRatio, 1.75));
    r.toneMapping = THREE.ACESFilmicToneMapping;
    r.shadowMap.enabled = true;
    r.shadowMap.type = THREE.PCFShadowMap;
    r.shadowMap.autoUpdate = false;
    this.shop = new ModelShop(from, this.air);
    // แท่นนี้ไม่มีลม ของนิ่งให้ดูทรงได้ชัด
    this.air.gust.value = 0;
    this.sun.castShadow = true;
    this.sun.shadow.mapSize.set(2048, 2048);
    this.scene.background = this.back;
    this.scene.add(this.sun, this.sun.target, this.dome, this.plate);
    const c = (this.controls = new OrbitControls(this.camera, canvas));
    c.enableDamping = true;
    c.dampingFactor = 0.08;
    c.autoRotateSpeed = 1.6;
    c.addEventListener("change", () => (this.dirty = true));
    this.watch = new ResizeObserver(() => this.resize());
    this.watch.observe(canvas);
    this.resize();
    this.frame = requestAnimationFrame(this.tick);
    // ช่องสำหรับตรวจงานตอนพัฒนา ไม่ติดไปกับเว็บที่ build
    if (import.meta.env.DEV) Object.assign(window, { stand: this });
  }

  /** เปลี่ยนชิ้นบนแท่น คืนจำนวนสามเหลี่ยม หรือ null ถ้ามีคำสั่งใหม่มาแทนแล้ว */
  async show(p: Piece, seed: number, keepView: boolean, light: boolean): Promise<number | null> {
    const ticket = ++this.asked;
    const next = await this.shop.make(p, seed, light);
    if (this.gone || ticket !== this.asked) {
      next.dispose();
      return null;
    }
    this.clear();
    this.model = next;
    this.scene.add(next.group);
    this.clock = 0;
    // สุ่มตัวใหม่ของชิ้นเดิม มองจากทิศเดิมจะได้เทียบกันได้
    const from = keepView ? this.camera.position.clone().sub(this.controls.target).normalize() : slant(p.lift);
    aim(this.camera, this.controls.target, next.box, from);
    const size = next.box.getSize(new THREE.Vector3()).length();
    this.controls.minDistance = size * 0.15;
    this.controls.maxDistance = size * 9;
    this.controls.update();
    this.dress(next);
    return next.triangles;
  }

  /** เปลี่ยนท่า ลอยอยู่ในอากาศคือไม่ต้องมีแท่น */
  setAct(act: number, aloft: boolean) {
    this.act = act;
    this.aloft = aloft;
    if (this.model) this.dress(this.model);
  }

  setLook(l: StandLook) {
    this.look = l;
    this.controls.autoRotate = l.spin;
    this.back.set(BACKS[l.back].color);
    this.dirty = true;
    if (this.model) this.dress(this.model);
  }

  /** ภาพเล็กของหนึ่งชิ้น วาดแทรกแล้ววาดภาพใหญ่ทับในจังหวะเดียว คนดูไม่เห็นภาพกระพริบ */
  async thumbnail(p: Piece): Promise<string> {
    const m = await this.shop.make(p, 1);
    if (this.gone) {
      m.dispose();
      return "";
    }
    const big = this.model;
    if (big) big.group.visible = false;
    this.scene.add(m.group);
    this.dress(m);
    const r = this.renderer;
    const camera = new THREE.PerspectiveCamera(FOV, 1, 0.01, 200);
    aim(camera, new THREE.Vector3(), m.box, slant(p.lift));
    const cut = THUMB / r.getPixelRatio();
    m.screen?.(THUMB, FOV);
    r.setViewport(0, 0, cut, cut);
    this.back.set(BACKS[FIRST_BACK[backOf(p)]].color);
    r.render(this.scene, camera);
    this.back.set(BACKS[this.look.back].color);
    const small = document.createElement("canvas");
    small.width = small.height = THUMB;
    small.getContext("2d")?.drawImage(this.canvas, 0, this.canvas.height - THUMB, THUMB, THUMB, 0, 0, THUMB, THUMB);
    this.scene.remove(m.group);
    m.dispose();
    if (big) {
      big.group.visible = true;
      this.dress(big);
    }
    this.resize();
    this.draw();
    return small.toDataURL("image/webp", 0.85);
  }

  /** ก้อนที่บันทึกได้ของชิ้นบนแท่น ไม่มีกิ่งรอง */
  forFile(): THREE.Object3D | null {
    const m = this.model;
    const whole = m?.forFile?.();
    if (!m || !whole) return null;
    if (!m.base) return whole;
    const copy = whole.clone();
    copy.remove(copy.children[whole.children.indexOf(m.base)]!);
    return copy;
  }

  /** ภาพบนแท่นตอนนี้ย่อเหลือกว้าง 400 จุด ใช้ตอนตรวจงาน */
  picture(): ImageData {
    this.draw();
    const c = document.createElement("canvas");
    c.width = 400;
    c.height = Math.round((400 * this.canvas.height) / this.canvas.width);
    const g = c.getContext("2d")!;
    g.drawImage(this.canvas, 0, 0, c.width, c.height);
    return g.getImageData(0, 0, c.width, c.height);
  }

  /** ซ่อนของกับแท่น ใช้พิสูจน์ว่าตัวตรวจจับแท่นว่างได้ */
  hide(on: boolean) {
    this.scene.children.forEach((o) => (o.visible = !on));
    if (!on && this.model) this.dress(this.model);
  }

  stop() {
    this.gone = true;
    cancelAnimationFrame(this.frame);
    this.watch.disconnect();
    this.controls.dispose();
    this.clear();
    this.shop.dispose();
    this.plate.geometry.dispose();
    this.plate.material.alphaMap?.dispose();
    this.plate.material.dispose();
    this.sun.dispose();
    this.renderer.dispose();
    this.renderer.forceContextLoss();
  }

  private clear() {
    if (!this.model) return;
    this.scene.remove(this.model.group);
    this.model.dispose();
    this.model = null;
  }

  /** จัดแท่น แสง และเงาให้พอดีกับขนาดของชิ้น ตั้งแต่ผึ้งถึงต้นไม้ใหญ่ */
  private dress(m: Model) {
    const big = m === this.model;
    const [middle, size] = [m.box.getCenter(new THREE.Vector3()), m.box.getSize(new THREE.Vector3())];
    const r = Math.max(size.length() / 2, 0.005);
    if (m.base) m.base.visible = this.look.base;
    this.plate.visible = m.grounded && !(big && this.aloft);
    const floor = (big ? m.reach?.(this.act) : null)?.min.y ?? m.box.min.y;
    this.plate.position.set(middle.x, floor - r * 0.002, middle.z);
    this.plate.scale.setScalar(Math.hypot(size.x, size.z) * 0.5 * 1.7);
    const { toSun } = daylight(9.5, this.look.turn);
    this.sun.target.position.copy(middle);
    this.sun.position
      .copy(toSun)
      .multiplyScalar(r * 5)
      .add(middle);
    this.sun.intensity = 4.6 * this.look.bright;
    this.dome.intensity = 1.9 * this.look.bright;
    const s = this.sun.shadow;
    const wide = r * (m.base ? 2.2 : 1.6);
    Object.assign(s.camera, { left: -wide, right: wide, top: wide, bottom: -wide, near: r, far: r * 10 });
    s.camera.updateProjectionMatrix();
    s.bias = -0.0006;
    s.normalBias = r * 0.004;
    const a = this.air;
    a.toSun.value.copy(toSun);
    a.glow.value.copy(this.sun.color).multiplyScalar(0.55 * this.look.bright);
    a.ambient.value.setScalar(0.42 * this.look.bright);
    this.renderer.shadowMap.needsUpdate = true;
    this.dirty = true;
  }

  private resize() {
    const { clientWidth: w, clientHeight: h } = this.canvas;
    if (!w || !h) return;
    this.renderer.setViewport(0, 0, w, h);
    this.renderer.setSize(w, h, false);
    this.camera.aspect = w / h;
    // จอแนวตั้งแคบ ถอยกล้องด้วยการเปิดมุมกว้างขึ้น ของจึงไม่ล้นข้าง
    const half = Math.tan(THREE.MathUtils.degToRad(FOV / 2));
    this.camera.fov = THREE.MathUtils.radToDeg(2 * Math.atan(half / Math.min(1, w / h)));
    this.camera.updateProjectionMatrix();
    this.model?.screen?.(this.canvas.height, this.camera.fov);
    this.dirty = true;
  }

  private draw() {
    this.model?.screen?.(this.canvas.height, this.camera.fov);
    this.renderer.render(this.scene, this.camera);
    this.dirty = false;
  }

  private tick = (now: number) => {
    this.frame = requestAnimationFrame(this.tick);
    const dt = Math.min(0.1, (now - this.last) / 1000);
    this.last = now;
    this.controls.update(dt);
    if (this.model?.move) {
      this.clock += dt;
      this.model.move(this.clock, this.act);
      // เงาต้องขยับตามขา
      this.renderer.shadowMap.needsUpdate = true;
      this.dirty = true;
    }
    if (this.dirty) this.draw();
  };
}

/** ทิศจากของไปหากล้องตอนเริ่ม เฉียงขวาเล็กน้อย ก้มมอง lift เรเดียน */
function slant(lift = 0.28) {
  const turn = 0.7;
  return new THREE.Vector3(Math.sin(turn) * Math.cos(lift), Math.sin(lift), Math.cos(turn) * Math.cos(lift));
}

/** วางกล้องทางทิศ from ให้เห็นทั้งชิ้นพอดี */
function aim(camera: THREE.PerspectiveCamera, target: THREE.Vector3, box: THREE.Box3, from: THREE.Vector3) {
  const size = box.getSize(new THREE.Vector3());
  const r = Math.max(size.y / 2, Math.hypot(size.x, size.z) * 0.43) * 1.16;
  const far = r / Math.sin(THREE.MathUtils.degToRad(FOV / 2));
  box.getCenter(target);
  camera.position.copy(from).multiplyScalar(far).add(target);
  camera.near = far / 60;
  camera.far = far * 12;
  camera.lookAt(target);
  camera.updateProjectionMatrix();
}

/** แท่นกลมขอบจาง รับเงา */
function makePlate() {
  const c = document.createElement("canvas");
  c.width = c.height = 256;
  const g = c.getContext("2d");
  if (g) {
    const fade = g.createRadialGradient(128, 128, 60, 128, 128, 128);
    fade.addColorStop(0, "#fff");
    fade.addColorStop(1, "#000");
    g.fillStyle = fade;
    g.fillRect(0, 0, 256, 256);
  }
  const m = new THREE.MeshStandardMaterial({
    color: "#3f4a2c",
    roughness: 1,
    transparent: true,
    depthWrite: false,
    alphaMap: new THREE.CanvasTexture(c),
  });
  const plate = new THREE.Mesh(new THREE.CircleGeometry(1, 72).rotateX(-Math.PI / 2), m);
  plate.receiveShadow = true;
  plate.renderOrder = -2;
  return plate;
}
