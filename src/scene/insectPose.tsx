import * as THREE from "three";
import { bugModel } from "../engine/life";

// ท่าของผีเสื้อ ดูจากภาพตัวจริง ตอนหุบปีกหน้าลู่ไปข้างหลังซ้อนใต้ปีกหลัง ตอนบินขาพับแนบอก

/** มุมยกปีกกับมุมลู่ไปข้างหลัง เรเดียน ยกศูนย์คือกางราบ */
type WingAngle = [lift: number, sweep: number];

export interface InsectPose {
  fore: WingAngle;
  hind: WingAngle;
  /** หัวเชิดขึ้น เรเดียน */
  pitch: number;
  /** ตัวกระเพื่อมขึ้นลง หน่วยเดียวกับตัวโมเดล */
  rise: number;
  /** ลอยอยู่ ขาพับเก็บ */
  aloft: boolean;
  /** โคนปีกหลังถ่างออกจากปีกหน้า เซนติเมตรในตัวโมเดล */
  gap: number;
}

interface Habit {
  /** เกาะพักแบบไหน shut หุบเกือบตลอด · slow เปิดปิดช้า ๆ · flat กางราบ */
  rest: "shut" | "slow" | "flat";
  /** ความเร็วกระพือเทียบกับผีเสื้อทั่วไป */
  tempo: number;
  /** ร่อนบ่อยแค่ไหน 0 ถึง 1 */
  glide: number;
  /** ปีกหน้ากับปีกหลังลู่ไปข้างหลังแค่ไหนตอนหุบ */
  fold: [fore: number, hind: number];
}

const COMMON: Habit = { rest: "slow", tempo: 1, glide: 0.2, fold: [0.95, 0.32] };
const HABITS: Record<string, Partial<Habit>> = {
  blue: { rest: "shut", tempo: 0.62, glide: 0.4 },
  viceroy: { glide: 0.5 },
  tiger: { tempo: 0.8, glide: 0.5, fold: [0.8, 0.25] },
  birdwing: { tempo: 0.58, glide: 0.6, fold: [0.85, 0.3] },
  peacock: { rest: "flat" },
  kite: { rest: "shut", tempo: 0.5, glide: 0.8, fold: [1.1, 0.35] },
  emerald: { rest: "flat", tempo: 0.85 },
  jezebel: { rest: "shut", tempo: 0.85 },
  zebra: { rest: "flat", tempo: 0.7, glide: 0.5, fold: [0.85, 0.35] },
  // มุมลู่ต้องตรงกับ LEAF_FOLD ใน models/butterflies/brushfoots.py เส้นกลางใบจึงต่อกัน
  leaf: { rest: "shut", tempo: 1.1, fold: [0.95, 0.4] },
  owl: { rest: "shut", tempo: 0.5, glide: 0.3, fold: [1.15, 0.35] },
  eighty: { rest: "shut", tempo: 1.5, glide: 0.1 },
  glass: { rest: "shut", tempo: 1.1, fold: [0.75, 0.4] },
  mourning: { rest: "flat", glide: 0.5 },
  postman: { tempo: 0.75, glide: 0.4, fold: [0.85, 0.35] },
  clipper: { rest: "flat", tempo: 0.9, glide: 0.8 },
  jay: { tempo: 1.5, glide: 0, fold: [0.75, 0.25] },
  brooke: { tempo: 0.6, glide: 0.5, fold: [0.8, 0.3] },
  apollo: { rest: "flat", tempo: 0.75, glide: 0.6 },
  // หางมังกรบินรัวปีกเหมือนแมลงปอ หางชี้ไปข้างหลังเสมอ
  dragon: { tempo: 2.4, glide: 0, fold: [0.62, 0.02] },
  malachite: { tempo: 0.9, glide: 0.4 },
  ulysses: { tempo: 0.8, glide: 0.2, fold: [0.85, 0.25] },
  map: { rest: "flat", glide: 0.7, fold: [0.8, 0.3] },
  icarus: { tempo: 1.6, glide: 0.1 },
  violet: { tempo: 1.5, glide: 0.1, fold: [0.75, 0.25] },
  lacewing: { tempo: 0.8, glide: 0.4, fold: [0.9, 0.32] },
  plain: { tempo: 0.65, glide: 0.5, fold: [0.95, 0.32] },
  tigerline: { tempo: 0.65, glide: 0.5, fold: [0.95, 0.32] },
  lime: { tempo: 1.25, glide: 0.1, fold: [0.8, 0.25] },
  mormon: { tempo: 0.75, glide: 0.35, fold: [0.8, 0.25] },
  almana: { glide: 0.6 },
  almanadry: { rest: "shut", glide: 0.6 },
  machaon: { tempo: 0.95, glide: 0.4, fold: [0.8, 0.25] },
  monarch: { tempo: 0.6, glide: 0.7, fold: [0.95, 0.32] },
  ilia: { tempo: 1.05, glide: 0.6 },
  pansy: { rest: "flat", tempo: 1.1, glide: 0.5 },
  orangetip: { rest: "shut", tempo: 1.2, glide: 0.1, fold: [1.1, 0.35] },
};

export function habitOf(file: string): Habit {
  const name = file.replace(/^butterfly-/, "").replace(/(-light)?\.glb$/, "");
  return { ...COMMON, ...HABITS[name] };
}

/** ผีเสื้อคือแมลงเลขศูนย์ฝั่ง Rust จังหวะกระพือจึงตรงกับตัวที่บินในป่า */
const beat = (clock: number, flying: boolean) => bugModel(0, 0, clock, flying)[5]!;
const { lerp, smoothstep } = THREE.MathUtils;

/** ปีกหน้าอยู่ด้านในของปีกหลังตอนหุบ และอยู่บนปีกหลังตอนกาง จึงยกสูงกว่าเสมอ */
const SHUT = 1.5;
const INNER = 0.09;
/** ตอนหุบซ้อนกันมาก ต้องห่างกว่านี้ขอบปีกหน้าจึงไม่ทะลุปีกหลัง */
const INNER_SHUT = 0.32;

/** ท่าเกาะ lift คือปีกยกแค่ไหน ยิ่งหุบยิ่งลู่ */
function perch(h: Habit, lift: number): InsectPose {
  const shut = smoothstep(lift, 0.3, SHUT);
  return {
    fore: [lift, lerp(0.12, h.fold[0], shut)],
    hind: [lift - lerp(INNER, INNER_SHUT, shut), lerp(0.04, h.fold[1], shut)],
    pitch: 0.08,
    rise: 0,
    aloft: false,
    gap: 0.16 * shut,
  };
}

/** act 0 กางปีก 1 เกาะพัก 2 บิน 3 หุบปีก */
export function insectPose(h: Habit, clock: number, act: number): InsectPose {
  if (act === 0) return perch(h, 0.3);
  if (act === 3) return perch(h, SHUT);
  if (act === 1) {
    // จังหวะพักของ Rust อยู่ราว 0.53 ถึง 1.37 แปลงเป็นศูนย์ถึงหนึ่ง
    const u = smoothstep(beat(clock, false), 0.5, 1.4);
    if (h.rest === "shut") return perch(h, SHUT - 0.5 * smoothstep(0.3 - u, 0, 0.3));
    return perch(h, h.rest === "flat" ? lerp(0.1, 0.42, u) : lerp(0.25, 1.42, u));
  }
  // ช่วงร่อน ปีกค้างเชิดนิดหนึ่ง
  const soar = h.glide * smoothstep(Math.sin(clock * 1.7), 0.25, 0.75);
  const lift = lerp(beat(clock * h.tempo, true), 0.32, soar);
  const late = lerp(beat(clock * h.tempo - 0.02, true), 0.26, soar);
  const up = smoothstep(lift, -0.6, 1.3);
  return {
    fore: [lift, lerp(-0.08, 0.42, up)],
    hind: [Math.min(late * 0.92, lift - lerp(0.05, 0.18, up)), lerp(0, 0.2, up)],
    pitch: 0.22 + 0.08 * up,
    // ปีกกดลงตัวลอยขึ้น
    rise: 0.4 * (0.35 - lift),
    aloft: true,
    gap: 0.12 * up,
  };
}
