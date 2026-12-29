import * as THREE from "three";
import { Engine } from "../engine/client";
import { animalPose, animalRig, bugModel } from "../engine/life";
import { ANIMALS, type Animal, type MeshData } from "../engine/types";
import type { Piece } from "../ui/items";
import type { Air } from "./air";
import { PLUMAGE } from "./animals";
import { Critters } from "./critters";
import { openInsect } from "./insects";
import { barkMaterial, furMaterial, furShadow, leafMaterial, leafShadow, solidMaterial, toGeometry } from "./materials";
import type { TreeScene } from "./TreeScene";

/** ของหนึ่งชิ้นที่พร้อมวางบนแท่น */
export interface Model {
  group: THREE.Group;
  /** กิ่งที่รองอยู่ ซ่อนได้ */
  base: THREE.Object3D | null;
  box: THREE.Box3;
  triangles: number;
  /** วางบนพื้น ไม่ลอยหรือเกาะกิ่ง */
  grounded: boolean;
  /** ขยับตามเวลา ไม่มีคือของนิ่ง */
  move?: (clock: number, act: number) => void;
  /** กล่องครอบของท่านี้ แท่นจะได้อยู่ใต้เท้าพอดี */
  reach?: (act: number) => THREE.Box3;
  /** แผ่นจุดเล็กต้องรู้ความสูงจอ */
  screen?: (pixels: number, fov: number) => void;
  /** ก้อนสำหรับบันทึก ไม่มีคือยังไม่มีโมเดลจริง */
  forFile?: () => THREE.Object3D;
  dispose: () => void;
}

/** ปั้นของทีละชิ้นด้วยตัวปั้นเดียวกับทั้งป่า ลายเปลือกกับแผ่นใบยืมจากต้นใหญ่ */
export class ModelShop {
  private engine = new Engine();
  private zoo = this.engine.run("zoo", null);
  private bark: THREE.MeshStandardMaterial;
  private leaf: THREE.MeshStandardMaterial;
  private solid: THREE.MeshStandardMaterial;
  private shadow: THREE.MeshDepthMaterial;
  private sheet: THREE.Texture;

  constructor(
    private from: TreeScene,
    private air: Air,
  ) {
    const g = from.world.ground;
    if (!g.leaf.map) throw new Error("แผ่นภาพใบยังไม่พร้อม");
    this.sheet = g.leaf.map;
    this.bark = barkMaterial(air);
    const { map, normalMap, aoMap, roughnessMap, metalnessMap } = g.bark;
    Object.assign(this.bark, { map, normalMap, aoMap, roughnessMap, metalnessMap });
    this.leaf = leafMaterial(this.sheet, air, "พืช");
    this.solid = solidMaterial(air);
    this.shadow = leafShadow(this.sheet, air);
  }

  /** light คือเอาตัวเบา มีเฉพาะโมเดลที่ปั้นใน Blender */
  make(p: Piece, seed: number, light = false): Promise<Model> {
    const s = p.source;
    if (s.from === "item") return this.item(s.name, seed);
    if (s.from === "animal") return this.animal(s.kind, s.male, seed);
    if (s.from === "file") return openInsect(`${s.file}${light ? "-light" : ""}.glb`);
    return Promise.resolve(s.from === "bug" ? this.bug(s.kind, seed) : this.tree());
  }

  private async item(name: string, seed: number): Promise<Model> {
    const d = await this.engine.run("item", { name, seed });
    const group = new THREE.Group();
    const made: THREE.BufferGeometry[] = [];
    const add = (data: MeshData, material: THREE.Material, label: string) => {
      if (!data.indices.length) return null;
      const mesh = this.piece(toGeometry(data), material, label);
      made.push(mesh.geometry);
      group.add(mesh);
      return mesh;
    };
    add(d.wood, this.bark, "เนื้อไม้");
    add(d.leaves, this.leaf, "ใบ");
    add(d.solid, this.solid, "ผิวเรียบ");
    if (!group.children.length) throw new Error(`ไม่รู้จักชิ้นชื่อ ${name}`);
    const box = new THREE.Box3().setFromObject(group);
    const triangles = count(group);
    const base = add(d.base, this.bark, "กิ่งรอง");
    return {
      group,
      base,
      box,
      triangles,
      grounded: !base && box.min.y < 0.3,
      forFile: () => group,
      dispose: () => made.forEach((g) => g.dispose()),
    };
  }

  /** ต้นใหญ่ยืมตาข่ายที่ปั้นไว้แล้ว ค่าปรับจึงเป็นค่าเดียวกับในป่า */
  private tree(): Model {
    const group = new THREE.Group();
    const skins = [this.bark, this.leaf, this.solid];
    this.from.tree.children.forEach((o, i) => {
      const skin = skins[i];
      if (o instanceof THREE.Mesh && o.visible && skin) group.add(this.piece(o.geometry, skin, o.name));
    });
    return {
      group,
      base: null,
      box: new THREE.Box3().setFromObject(group),
      triangles: count(group),
      grounded: true,
      forFile: () => group,
      dispose: () => {},
    };
  }

  private async animal(name: Animal, male: boolean, seed: number): Promise<Model> {
    const kind = ANIMALS.indexOf(name);
    const { skin, joints } = (await this.zoo).zoo[kind]!;
    const poses = new THREE.DataTexture(
      new Float32Array(joints * 16),
      joints * 4,
      1,
      THREE.RGBAFormat,
      THREE.FloatType,
    );
    const geometry = toGeometry(skin);
    const mesh = new THREE.InstancedMesh(geometry, furMaterial(this.air, poses), 1);
    const tint = new THREE.Color(name === "bird" ? PLUMAGE[seed % PLUMAGE.length] : "#ffffff");
    mesh.setMatrixAt(0, new THREE.Matrix4());
    mesh.setColorAt(0, tint);
    mesh.frustumCulled = false;
    mesh.castShadow = mesh.receiveShadow = true;
    const shade = (mesh.customDepthMaterial = furShadow(poses));
    const move = (clock: number, act: number) => {
      (poses.image.data as Float32Array).set(animalPose(kind, act, male, clock));
      poses.needsUpdate = true;
    };
    move(0, 0);
    return {
      group: new THREE.Group().add(mesh),
      base: null,
      box: posedBox(skin, poses.image.data as Float32Array),
      triangles: skin.indices.length / 3,
      grounded: true,
      move,
      reach: (act) => posedBox(skin, animalPose(kind, act, male, 0)),
      forFile: () => rigged(skin, animalRig(kind), tint, name === "deer" && !male),
      dispose: () => {
        geometry.dispose();
        mesh.material.dispose();
        shade.dispose();
        poses.dispose();
      },
    };
  }

  /** แมลงวาดด้วยตัววาดเดียวกับทั้งฝูง แค่มีตัวเดียว */
  private bug(kind: number, seed: number): Model {
    const tint = (seed * 0.2 + 0.1) % 1;
    // เริ่มที่จังหวะหิ่งห้อยสว่าง ภาพเล็กจึงไม่มืด
    let row = bugModel(kind, tint, 0.3, false);
    const winged = row.length === 10;
    const none = new Float32Array(0);
    const one = { winged: () => (winged ? row : none), dots: () => (winged ? none : row) };
    const crowd = new Critters(this.sheet, this.air, one);
    crowd.update(one);
    const wide = winged ? Math.max(row[6]!, row[7]! * 0.6) : row[3]! * (row[5]! > 1.5 ? 2.6 : 0.9);
    return {
      group: crowd.group,
      base: null,
      box: new THREE.Box3(new THREE.Vector3(-wide, -wide, -wide), new THREE.Vector3(wide, wide, wide)),
      triangles: winged ? 8 : 0,
      grounded: false,
      move: (clock) => {
        row = bugModel(kind, tint, clock, false);
        crowd.update(one);
      },
      screen: (pixels, fov) => crowd.setScreen(pixels, fov, 2000),
      dispose: () => crowd.dispose(),
    };
  }

  private piece(geometry: THREE.BufferGeometry, material: THREE.Material, name: string) {
    const mesh = new THREE.Mesh(geometry, material);
    mesh.name = name;
    mesh.castShadow = mesh.receiveShadow = true;
    if (material === this.leaf) mesh.customDepthMaterial = this.shadow;
    return mesh;
  }

  dispose() {
    this.engine.stop();
    for (const m of [this.bark, this.leaf, this.solid, this.shadow]) m.dispose();
  }
}

function count(group: THREE.Object3D) {
  let n = 0;
  group.traverse((o) => {
    if (o instanceof THREE.Mesh) n += (o.geometry.index?.count ?? 0) / 3;
  });
  return n;
}

/** จุดผิวที่ i ขยับตามข้อไหนบ้าง สองข้อกับน้ำหนักของข้อที่สอง แกะแบบเดียวกับ furMaterial */
function grip(d: MeshData, i: number): [first: number, second: number, share: number] {
  const pair = Math.floor(d.uvs[i * 2]! + 0.5);
  return [pair % 64, Math.floor(pair / 64), d.uvs[i * 2 + 1]!];
}

/** กล่องครอบของสัตว์ในท่านี้จริง ๆ ปีกหุบกับเขาที่ซ่อนจึงไม่นับ ดูทีละสามจุดก็พอดีตัว */
function posedBox(d: MeshData, poses: Float32Array): THREE.Box3 {
  const joints = Array.from({ length: poses.length / 16 }, (_, j) => new THREE.Matrix4().fromArray(poses, j * 16));
  const box = new THREE.Box3();
  const [a, b] = [new THREE.Vector3(), new THREE.Vector3()];
  for (let i = 0; i < d.positions.length / 3; i += 3) {
    const [first, second, share] = grip(d, i);
    a.fromArray(d.positions, i * 3);
    b.copy(a).applyMatrix4(joints[second]!);
    box.expandByPoint(a.applyMatrix4(joints[first]!).lerp(b, share));
  }
  return box;
}

/** สัตว์ในท่ายืนตรงพร้อมกระดูกจริง โปรแกรมปั้นอย่าง Blender จัดท่าต่อได้ */
function rigged(d: MeshData, rig: Float32Array, tint: THREE.Color, hornless: boolean): THREE.Object3D {
  const bones: THREE.Bone[] = [];
  const spot = (i: number) => new THREE.Vector3().fromArray(rig, i * 4 + 1);
  for (let i = 0; i < rig.length / 4; i++) {
    const bone = new THREE.Bone();
    bone.name = `joint-${i}`;
    const parent = rig[i * 4]!;
    bone.position.copy(spot(i));
    if (parent >= 0) {
      bone.position.sub(spot(parent));
      bones[parent]!.add(bone);
    }
    bones.push(bone);
  }
  const n = d.positions.length / 3;
  const [index, weight] = [new Uint16Array(n * 4), new Float32Array(n * 4)];
  for (let i = 0; i < n; i++) {
    const [first, second, share] = grip(d, i);
    index.set([first, second], i * 4);
    weight.set([1 - share, share], i * 4);
  }
  const g = toGeometry(d);
  g.deleteAttribute("uv");
  g.setAttribute("skinIndex", new THREE.BufferAttribute(index, 4));
  g.setAttribute("skinWeight", new THREE.BufferAttribute(weight, 4));
  const skin = new THREE.MeshStandardMaterial({ vertexColors: true, roughness: 0.96, color: tint, name: "ขนสัตว์" });
  const mesh = new THREE.SkinnedMesh(g, skin);
  mesh.name = "ผิว";
  mesh.add(bones[0]!);
  mesh.updateMatrixWorld(true);
  mesh.bind(new THREE.Skeleton(bones));
  // เขากวางเป็นข้อเดียวแยก ตัวเมียย่อจนหาย แบบเดียวกับในป่า
  if (hornless) bones[ANTLERS]!.scale.setScalar(0.0001);
  return mesh;
}
/** ลำดับข้อของเขา ตรงกับ deer::ANTLERS ฝั่ง Rust */
const ANTLERS = 3;
