/** สภาพอากาศสำเร็จรูป กดแล้วตั้งแถบทั้งหมดของหมวดอากาศให้ จากนั้นปรับต่อเองได้ */
export type Weather = "clear" | "cloudy" | "rain" | "storm" | "fog" | "after" | "snow";

export interface Climate {
  cloud: number;
  rain: number;
  fog: number;
  gust: number;
  wet: number;
  lightning: number;
  rainbow: number;
  /** หิมะที่กำลังตก */
  snow: number;
  /** หิมะทับถมบนพื้น 1 คือราวครึ่งเมตร */
  deep: number;
}

const DRY = { snow: 0, deep: 0 };

export const CLIMATES: Record<Weather, Climate> = {
  clear: { cloud: 0.34, rain: 0, fog: 0, gust: 1, wet: 0, lightning: 0, rainbow: 0, ...DRY },
  cloudy: { cloud: 0.76, rain: 0, fog: 0.12, gust: 1.2, wet: 0, lightning: 0, rainbow: 0, ...DRY },
  rain: { cloud: 0.92, rain: 0.6, fog: 0.3, gust: 1.3, wet: 1, lightning: 0, rainbow: 0, ...DRY },
  storm: { cloud: 1, rain: 1, fog: 0.42, gust: 3, wet: 1, lightning: 1, rainbow: 0, ...DRY },
  fog: { cloud: 0.55, rain: 0, fog: 1, gust: 0.4, wet: 0.4, lightning: 0, rainbow: 0, ...DRY },
  after: { cloud: 0.46, rain: 0, fog: 0.12, gust: 0.7, wet: 0.95, lightning: 0, rainbow: 1, ...DRY },
  snow: { cloud: 0.9, rain: 0, fog: 0.26, gust: 0.7, wet: 0, lightning: 0, rainbow: 0, snow: 0.75, deep: 0.25 },
};

/** หิมะตกต่อเนื่องแล้วกองได้สูงสุดเท่านี้ กับความเร็วที่กองต่อวินาที */
export const HEAP = { most: 1.5, pace: 0.045 };

/** ลำดับที่อากาศเปลี่ยนเอง กับเวลาที่แต่ละแบบอยู่ วินาที */
export const CYCLE: [Weather, number][] = [
  ["clear", 40],
  ["cloudy", 22],
  ["rain", 34],
  ["storm", 26],
  ["after", 34],
  ["fog", 26],
];

/** ความเร็วเข้าหาค่าเป้าหมายต่อวินาที เปียกเร็วแต่แห้งช้า */
const RISE: Climate = {
  cloud: 0.55,
  rain: 0.6,
  fog: 0.4,
  gust: 0.7,
  wet: 0.35,
  lightning: 1,
  rainbow: 0.22,
  snow: 0.5,
  deep: 0.3,
};

/** ขยับอากาศตอนนี้เข้าหาที่ตั้งไว้ คืน true ถ้ายังไม่ถึง */
export function approach(now: Climate, goal: Climate, dt: number): boolean {
  let moving = false;
  for (const k of Object.keys(now) as (keyof Climate)[]) {
    // ฝนตกอยู่ ผิวต้องเปียกแม้แถบความเปียกตั้งไว้ต่ำ
    const want = k === "wet" ? Math.max(goal.wet, Math.min(1, goal.rain * 2.5)) : goal[k];
    const rate = k === "wet" && want < now.wet ? 0.07 : RISE[k];
    const gap = want - now[k];
    if (Math.abs(gap) < 0.002) {
      now[k] = want;
      continue;
    }
    now[k] += gap * Math.min(1, rate * dt * 2.2);
    moving = true;
  }
  return moving;
}

/** ฟ้าแลบเป็นชุดสั้น ๆ เว้นอย่างน้อยหกวินาที ไม่กะพริบถี่ */
export class Lightning {
  private next = 4;
  private age = 9;
  power = 0;
  /** เพิ่งแลบในจังหวะนี้ */
  struck = false;

  tick(dt: number, much: number) {
    this.struck = false;
    this.age += dt;
    this.next -= dt * Math.min(1.5, much);
    if (much > 0.02 && this.next <= 0) {
      this.age = 0;
      this.struck = true;
      this.next = 6 + Math.random() * 9;
    }
    const calm = matchMedia("(prefers-reduced-motion: reduce)").matches ? 0.25 : 1;
    const a = this.age;
    this.power = (Math.exp(-a * 9) + 0.7 * Math.exp(-Math.pow((a - 0.22) * 12, 2))) * Math.min(1, much) * calm;
    if (a > 1.2) this.power = 0;
    return this.power;
  }
}
