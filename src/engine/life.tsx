import init, {
  FloorParams,
  Life,
  Mood,
  TreeParams,
  animal_pose as animalPose,
  animal_rig as animalRig,
  bug_model as bugModel,
  ground_height,
} from "../../engine/pkg/tree_engine.js";
import wasmUrl from "../../engine/pkg/tree_engine_bg.wasm?url";
import { FLOOR_KEYS, TREE_KEYS, type FloorSettings, type Params } from "./types";

/** ท่าและโครงของตัวเดียวบนแท่น เรียกได้หลัง wakeLife เสร็จแล้ว */
export { animalPose, animalRig, bugModel };

export interface MoodValues {
  night: number;
  rain: number;
  gust: number;
  relief: number;
  butterflies: number;
  bees: number;
  dragonflies: number;
  fireflies: number;
  birds: number;
  rabbits: number;
  hedgehogs: number;
  deer: number;
  squirrels: number;
  /** หิมะหนากี่เมตร */
  deep: number;
}

/** สมองแมลงและนกจาก Rust ทำงานในเธรดหน้าเว็บ คิดเฟรมละไม่ถึงหนึ่งมิลลิวินาที */
export interface LifeSim {
  step(dt: number, m: MoodValues): void;
  winged(): Float32Array;
  dots(): Float32Array;
  /** เมทริกซ์ 16 ค่าต่อข้อต่อ เรียงทีละตัว */
  animals(kind: number): Float32Array;
  /** เงาใต้ตัว x y z รัศมี */
  shades(): Float32Array;
  /** ต้นไม้เปลี่ยนทรงหรือรังย้าย */
  plant(t: Params, nest: number[]): void;
  free(): void;
}

function treeOf(t: Params) {
  const p = new TreeParams();
  for (const k of TREE_KEYS) p[k] = t[k];
  return p;
}

let ready: Promise<unknown> | null = null;

export async function wakeLife(): Promise<{
  life(f: FloorSettings, t: Params, nest: number[]): LifeSim;
  height(x: number, z: number, relief: number): number;
}> {
  ready ??= init({ module_or_path: wasmUrl });
  await ready;
  return {
    height: ground_height,
    life(f, t, nest) {
      const p = new FloorParams();
      for (const k of FLOOR_KEYS) p[k] = f[k];
      const tree = treeOf(t);
      const sim = new Life(p, tree, new Float32Array(nest));
      p.free();
      tree.free();
      const mood = new Mood();
      return {
        step(dt, m) {
          Object.assign(mood, m);
          sim.step(dt, mood);
        },
        winged: () => sim.winged(),
        dots: () => sim.dots(),
        animals: (kind) => sim.animals(kind),
        shades: () => sim.shades(),
        plant(t, nest) {
          const p = treeOf(t);
          sim.plant(p, new Float32Array(nest));
          p.free();
        },
        free() {
          sim.free();
          mood.free();
        },
      };
    },
  };
}
