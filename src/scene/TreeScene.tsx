import * as THREE from "three";
import { OrbitControls } from "three/examples/jsm/controls/OrbitControls.js";
import type {
  Animal,
  BarkData,
  FloorData,
  FloorSettings,
  Params,
  SheetData,
  TreeData,
  WoodsData,
  ZooData,
} from "../engine/types";
import { Follow } from "./follow";
import type { Look } from "./look";
import { dressBark, leafPicture, toGeometry } from "./materials";
import { Views, type ViewName } from "./views";
import type { Nature } from "./wildlife";
import { World } from "./world";

/** ของที่ขยับเองไม่ต้องลื่นเท่าตอนหมุน จำกัดไว้ให้การ์ดจอพัก ฝนกับนกต้องถี่กว่าลมอย่างเดียว */
const CALM_MS = 1000 / 34;
/** จุดภาพต่อหน่วยจอที่ความคมเต็ม จอละเอียดมากก็ไม่เกินนี้ */
const MOST_SHARP = Math.min(devicePixelRatio, 1.75);
/** ฉากสามมิติทั้งหมด พื้นเรียบที่ไม่มีลมจะวาดใหม่เฉพาะตอนมีอะไรขยับ */
export class TreeScene {
  readonly tree = new THREE.Group();
  readonly controls: OrbitControls;
  readonly world: World;
  readonly renderer: THREE.WebGLRenderer;
  readonly scene = new THREE.Scene();
  readonly camera = new THREE.PerspectiveCamera(46, 1.5, 0.05, 320);
  /** วาดไปแล้วกี่ภาพ ตัวเลข FPS บนจอนับจากตรงนี้ */
  frames = 0;
  private views: Views;
  private wood: THREE.Mesh<THREE.BufferGeometry, THREE.MeshStandardMaterial>;
  private leaves: THREE.Mesh<THREE.BufferGeometry, THREE.MeshStandardMaterial>;
  private solid: THREE.Mesh<THREE.BufferGeometry, THREE.MeshStandardMaterial>;
  private watch: ResizeObserver;
  private drawn = 0;
  private frame = 0;
  private dirty = true;
  private live = false;
  private spin = false;
  private chase: Follow;

  constructor(
    private canvas: HTMLCanvasElement,
    shot: number[],
    sheet: SheetData,
    nature: Nature,
    zoo: ZooData,
    on: { grab: () => void; lost: () => void },
  ) {
    canvas.addEventListener("webglcontextlost", on.lost, { once: true });
    this.renderer = openRenderer(canvas);
    const c = (this.controls = openControls(this.camera, canvas));
    this.views = new Views(this.camera, c, shot);
    c.addEventListener("start", () => {
      this.views.cancel();
      on.grab();
    });
    c.addEventListener("change", () => (this.dirty = true));

    const map = leafPicture(sheet.sheet, sheet.width);
    // เปลือก ใบ และหิน ใช้วัสดุชุดเดียวกันทั้งต้นไม้และพื้นป่า เปียกพร้อมกัน
    this.world = new World(this.scene, this.renderer, map, nature, zoo);
    this.chase = new Follow(this.world, this.camera, c);
    const m = this.world.ground;
    this.wood = this.piece("เนื้อไม้", m.bark);
    this.leaves = this.piece("ใบ", m.leaf);
    this.leaves.customDepthMaterial = m.shadow;
    this.wood.renderOrder = -1;
    this.leaves.renderOrder = 1;
    this.solid = this.piece("ไข่นกและเห็ด", m.solid);
    this.tree.name = "ต้นไม้";
    this.scene.add(this.tree, this.world.group);

    // เบราว์เซอร์ยอมให้มีเสียงหลังผู้ใช้แตะหน้าเว็บแล้วเท่านั้น
    addEventListener("pointerdown", this.hear);
    addEventListener("keydown", this.hear);
    this.watch = new ResizeObserver(() => this.resize());
    this.watch.observe(canvas);
    this.resize();
    this.views.jump("photo");
    this.frame = requestAnimationFrame(this.tick);
  }

  private hear = () => this.world.sound.wake();

  private piece(name: string, material: THREE.MeshStandardMaterial) {
    const mesh = new THREE.Mesh(new THREE.BufferGeometry(), material);
    mesh.name = name;
    mesh.castShadow = mesh.receiveShadow = true;
    mesh.frustumCulled = false;
    this.tree.add(mesh);
    return mesh;
  }

  /** เตรียมการ์ดจอให้เสร็จก่อนเปิดฉาก ระหว่างนั้นหน้าเว็บไม่ค้าง */
  async reveal() {
    this.world.settle();
    this.world.tick(0, performance.now(), this.camera);
    await this.renderer.compileAsync(this.scene, this.camera);
    this.live = true;
    this.refresh(true);
  }

  setTree(d: TreeData, p: Params) {
    for (const [mesh, data] of [
      [this.wood, d.wood],
      [this.leaves, d.leaves],
      [this.solid, d.solid],
    ] as const) {
      mesh.geometry.dispose();
      mesh.geometry = toGeometry(data);
      mesh.visible = data.indices.length > 0;
    }
    this.views.setNest(d.nest);
    this.world.setTree(p, p.eggs < 0 ? [] : d.nest);
    this.refresh(true);
  }

  setFloor(d: FloorData, f: FloorSettings) {
    this.world.setFloor(d, f);
    this.refresh(true);
  }

  setWoods(d: WoodsData) {
    this.world.setWoods(d);
    this.refresh(false);
  }

  setBark(d: BarkData) {
    dressBark(this.wood.material, d);
    this.refresh(false);
  }

  setLook(l: Look) {
    this.world.setLook(l);
    if (l.sound && navigator.userActivation?.hasBeenActive) this.world.sound.wake();
    this.spin = this.controls.autoRotate = l.spin;
    const ratio = MOST_SHARP * l.sharp;
    if (Math.abs(ratio - this.renderer.getPixelRatio()) > 0.004) {
      this.renderer.setPixelRatio(ratio);
      this.world.screen(this.camera, this.canvas.height);
    }
    this.refresh(true);
  }

  /** พักการวาดทั้งป่า ตอนหน้าอื่นบังอยู่ */
  pause(on: boolean) {
    this.live = !on;
    this.drawn = performance.now();
    // ชดเชยเวลาที่พักไปสามวินาที เปิดเว็บมาที่หน้าอื่นก่อน สัตว์จะได้ออกมาครบตอนกลับเข้าป่า
    if (!on) for (let i = 0; i < 30; i++) this.world.tick(0.1, this.drawn, this.camera);
    this.refresh(true);
  }

  /** กล้องตามสัตว์ คืน false ถ้าไม่มีตัวให้ตาม */
  follow(name: Animal): boolean {
    this.views.cancel();
    this.dirty = true;
    return this.chase.start(name);
  }

  go(name: ViewName) {
    this.chase.stop();
    this.views.go(name);
    this.dirty = true;
  }

  jump(name: ViewName) {
    this.chase.stop();
    this.views.jump(name);
    this.dirty = true;
  }

  /** จำนวนสามเหลี่ยมของต้นไม้ กับทั้งฉาก */
  count() {
    const n = (m: THREE.Mesh) => (m.geometry.index?.count ?? 0) / 3;
    let all = 0;
    this.scene.traverse((o) => {
      if (o instanceof THREE.Mesh && !(o.geometry instanceof THREE.InstancedBufferGeometry)) all += n(o);
    });
    return { tree: n(this.wood) + n(this.leaves) + n(this.solid), all };
  }

  stop() {
    cancelAnimationFrame(this.frame);
    removeEventListener("pointerdown", this.hear);
    removeEventListener("keydown", this.hear);
    this.watch.disconnect();
    this.controls.dispose();
    this.world.dispose();
    this.renderer.dispose();
  }

  private refresh(shadow: boolean) {
    if (shadow) this.renderer.shadowMap.needsUpdate = true;
    this.dirty = true;
  }

  private resize() {
    const { clientWidth: w, clientHeight: h } = this.canvas;
    if (!w || !h) return;
    this.renderer.setSize(w, h, false);
    this.views.fit(w / h);
    this.world.screen(this.camera, this.canvas.height);
    this.dirty = true;
    if (this.live) this.draw(performance.now());
  }

  /** วาดหนึ่งภาพ โลกเดินตามเวลาที่ผ่านไปจริง */
  draw(now: number) {
    const dt = Math.min(0.1, Math.max(0, (now - this.drawn) / 1000));
    this.drawn = now;
    this.chase.step(dt);
    // กล้องห้ามจมใต้ดิน ดินเป็นเนินจึงถามความสูงตรงนั้น
    const p = this.camera.position;
    p.y = Math.max(this.world.height(p.x, p.z) + 0.22, p.y);
    if (this.world.tick(dt, now, this.camera)) this.renderer.shadowMap.needsUpdate = true;
    this.renderer.toneMappingExposure = this.world.exposure;
    this.renderer.render(this.scene, this.camera);
    this.frames++;
    this.dirty = false;
  }

  private tick = (now: number) => {
    this.frame = requestAnimationFrame(this.tick);
    if (!this.live) return;
    if (this.views.step(now)) this.dirty = true;
    this.controls.update();
    const alive = this.world.restless && now - this.drawn >= CALM_MS;
    if (this.dirty || alive || this.spin) this.draw(now);
  };
}

function openRenderer(canvas: HTMLCanvasElement) {
  try {
    const r = new THREE.WebGLRenderer({ canvas, antialias: true, powerPreference: "high-performance" });
    r.setPixelRatio(MOST_SHARP * 0.9);
    r.toneMapping = THREE.ACESFilmicToneMapping;
    r.shadowMap.enabled = true;
    r.shadowMap.type = THREE.PCFShadowMap;
    r.shadowMap.autoUpdate = false;
    return r;
  } catch {
    throw new Error("เบราว์เซอร์เปิดการ์ดจอให้หน้านี้ไม่ได้ รอสองนาทีแล้ว");
  }
}

function openControls(camera: THREE.Camera, canvas: HTMLCanvasElement) {
  const c = new OrbitControls(camera, canvas);
  c.enableDamping = true;
  c.dampingFactor = 0.08;
  c.minDistance = 0.3;
  c.maxDistance = 25;
  c.zoomToCursor = true;
  c.autoRotateSpeed = 0.9;
  return c;
}
