import * as THREE from "three";
import type { FloorData, MeshData, WoodsData } from "../engine/types";
import type { Air } from "./air";
import { barkMaterial, leafMaterial, leafShadow, snowMaterial, solidMaterial, soilMaterial, toGeometry } from "./materials";
import { paintSoil } from "./paint";

/** พื้นป่าใกล้ต้น ป่ารอบลาน ผืนหิมะ และวัสดุที่ต้นไม้ใช้ร่วมกัน */
export class Ground {
  readonly group = new THREE.Group();
  readonly bark: THREE.MeshStandardMaterial;
  readonly solid: THREE.MeshStandardMaterial;
  readonly leaf: THREE.MeshStandardMaterial;
  readonly shadow: THREE.MeshDepthMaterial;
  private soil: THREE.MeshStandardMaterial;
  private snow: THREE.MeshStandardMaterial;
  private near = new THREE.Group();
  private far = new THREE.Group();
  private blanket: THREE.Mesh | null = null;

  constructor(sheet: THREE.Texture, air: Air) {
    this.bark = barkMaterial(air);
    this.solid = solidMaterial(air);
    this.snow = snowMaterial(air);
    this.snow.envMapIntensity = 0.12;
    this.leaf = leafMaterial(sheet, air, "พืชของป่า");
    this.shadow = leafShadow(sheet, air);
    const map = new THREE.CanvasTexture(paintSoil());
    map.colorSpace = THREE.SRGBColorSpace;
    map.wrapS = map.wrapT = THREE.RepeatWrapping;
    map.anisotropy = 8;
    this.soil = soilMaterial(map, air);
    this.near.name = "ใกล้";
    this.far.name = "ไกล";
    this.group.add(this.near, this.far);
  }

  /** พื้นป่าใกล้ต้น ทอดเงาและรับเงา */
  setNear(d: FloorData) {
    empty(this.near);
    const soil = this.piece(this.near, d.soil, this.soil, false);
    this.piece(this.near, d.leaves, this.leaf, true);
    this.piece(this.near, d.wood, this.bark, true);
    this.piece(this.near, d.solid, this.solid, true);
    if (!soil) return;
    // ผืนหิมะยืมตาข่ายของดิน ไม่เพิ่มหน่วยความจำ
    this.blanket = new THREE.Mesh(soil.geometry, this.snow);
    this.blanket.name = "หิมะ";
    this.blanket.receiveShadow = true;
    this.blanket.visible = false;
    this.near.add(this.blanket);
  }

  /** ป่ารอบลาน ไกลเกินระยะเงา */
  setFar(d: WoodsData) {
    empty(this.far);
    this.piece(this.far, d.leaves, this.leaf, false);
    this.piece(this.far, d.wood, this.bark, false);
  }

  show(all: boolean, woods: boolean, deep: number) {
    this.group.visible = all;
    this.far.visible = woods;
    if (this.blanket) this.blanket.visible = deep > 0.004;
  }

  /** เงาสะท้อนฟ้าบนผิวเปียก เปลือกไม้คงด้านไว้เสมอ */
  shine(wet: number) {
    this.bark.envMapIntensity = 0.08 + 0.1 * wet;
    this.soil.envMapIntensity = 0.1 + 0.8 * wet;
    this.solid.envMapIntensity = 0.12 + 0.3 * wet;
    this.leaf.envMapIntensity = 0.08 + 0.1 * wet;
  }

  reflect(sky: THREE.Texture) {
    for (const m of [this.bark, this.soil, this.solid, this.leaf, this.snow]) {
      if (!m.envMap) m.needsUpdate = true;
      m.envMap = sky;
    }
  }

  private piece(home: THREE.Group, data: MeshData, material: THREE.Material, shadow: boolean) {
    if (data.indices.length === 0) return null;
    const mesh = new THREE.Mesh(toGeometry(data), material);
    mesh.receiveShadow = home === this.near;
    mesh.castShadow = shadow;
    // ของทึบก่อน แล้วใบไม้ใกล้ แล้วป่าไกล จุดที่โดนบังไม่ต้องระบายซ้ำ
    mesh.renderOrder = home === this.far ? 2 : material === this.leaf ? 1 : 0;
    if (material === this.leaf) mesh.customDepthMaterial = this.shadow;
    home.add(mesh);
    return mesh;
  }
}

function empty(g: THREE.Group) {
  for (const o of [...g.children]) {
    if (o instanceof THREE.Mesh) o.geometry.dispose();
    o.removeFromParent();
  }
}
