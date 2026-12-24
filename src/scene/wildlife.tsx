import * as THREE from "three";
import type { LifeSim } from "../engine/life";
import type { FloorSettings, Params, ZooData } from "../engine/types";
import type { Air } from "./air";
import { Animals } from "./animals";
import { Critters } from "./critters";
import type { Look } from "./look";
import type { Climate } from "./weather";

export interface Nature {
  life(f: FloorSettings, t: Params, nest: number[]): LifeSim;
  height(x: number, z: number, relief: number): number;
}

/** ค่าที่เปลี่ยนแล้วแนวกิ่งหรือรังย้ายที่ */
const SHAPE = ["thickness", "crook", "lumps", "seed", "eggs"] as const;

/** สิ่งมีชีวิตทั้งหมด สมองอยู่ฝั่ง Rust ที่นี่ปลุก เดิน และส่งไปวาด */
export class Wildlife {
  readonly group = new THREE.Group();
  readonly animals: Animals;
  private critters: Critters | null = null;
  private life: LifeSim | null = null;
  private tree: { p: Params; nest: number[] } | null = null;
  private ground: FloorSettings | null = null;
  private lens: [pixels: number, fov: number] = [1000, 46];

  constructor(
    private sheet: THREE.Texture,
    private air: Air,
    private nature: Nature,
    zoo: ZooData,
  ) {
    this.animals = new Animals(zoo, air);
    this.group.add(this.animals.group);
  }

  /** พื้นป่าเปลี่ยน ดอกไม้กับสิ่งกีดขวางย้าย เริ่มชีวิตใหม่ */
  setGround(f: FloorSettings) {
    this.ground = f;
    this.wake();
  }

  /** ต้นไม้ปั้นเสร็จ บอกสัตว์ว่ากิ่งกับรังอยู่ตรงไหน */
  setTree(p: Params, nest: number[]) {
    const before = this.tree?.p;
    this.tree = { p, nest };
    if (!this.life) this.wake();
    else if (!before || SHAPE.some((k) => before[k] !== p[k])) this.life.plant(p, nest);
  }

  /** เริ่มเมื่อมีครบทั้งพื้นและต้น */
  private wake() {
    if (!this.ground || !this.tree) return;
    this.life?.free();
    this.life = this.nature.life(this.ground, this.tree.p, this.tree.nest);
    if (this.critters) {
      this.group.remove(this.critters.group);
      this.critters.dispose();
    }
    this.critters = new Critters(this.sheet, this.air, this.life);
    this.critters.setScreen(...this.lens);
    this.group.add(this.critters.group);
  }

  setScreen(pixels: number, fov: number) {
    this.lens = [pixels, fov];
    this.critters?.setScreen(pixels, fov);
  }

  step(dt: number, night: number, l: Look, n: Climate, relief: number) {
    if (!this.life || !this.critters) return;
    // หน้าหนาวแมลงแทบไม่ออก
    const warm = 1 - 0.96 * this.air.season.value.w;
    this.life.step(dt, {
      night,
      rain: n.rain,
      gust: n.gust,
      relief,
      deep: this.air.deep.value,
      butterflies: l.butterflies * warm,
      bees: l.bees * warm,
      dragonflies: l.dragonflies * warm,
      fireflies: l.fireflies * warm,
      birds: l.birds,
      rabbits: l.rabbits,
      hedgehogs: l.hedgehogs,
      deer: l.deer,
      squirrels: l.squirrels,
    });
    this.critters.update(this.life);
    this.animals.update(this.life, this.air);
  }

  dispose() {
    this.life?.free();
    this.critters?.dispose();
    this.animals.dispose();
  }
}
