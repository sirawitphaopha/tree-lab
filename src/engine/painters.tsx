import { Engine } from "./client";
import type { BarkData, FloorSettings, Params } from "./types";

/** ทีมคำนวณหลายเธรด แบ่งลายเปลือกเป็นแถบแล้ววาดพร้อมกัน และปั้นพื้นป่าคู่ขนานไปกับต้นไม้ */
export class Painters {
  // เหลือเธรดไว้ให้หน้าเว็บกับตัวปั้นต้น
  private team = Array.from(
    { length: Math.max(3, Math.min(6, (navigator.hardwareConcurrency || 4) - 2)) },
    () => new Engine(),
  );

  private get(i: number): Engine {
    const e = this.team[i % this.team.length];
    if (!e) throw new Error("เปิดเธรดคำนวณไม่ได้");
    return e;
  }

  async bark(params: Params, size: number): Promise<BarkData> {
    const n = this.team.length;
    const row = (i: number) => Math.round((size * i) / n);
    const parts = await Promise.all(
      this.team.map((e, i) => e.run("bark", { size, from: row(i), to: row(i + 1), params })),
    );
    const join = (pick: (b: BarkData) => Uint8Array) => {
      const all = new Uint8Array(size * size * 4);
      parts.forEach((b, i) => all.set(pick(b), row(i) * size * 4));
      return all;
    };
    return { size, color: join((b) => b.color), normal: join((b) => b.normal), surface: join((b) => b.surface) };
  }

  /** แผ่นภาพใบ ดอก และปีก ทำครั้งเดียวตอนเปิดหน้า */
  sheet(seed: number) {
    return this.get(0).run("sheet", { seed });
  }
  /** รูปร่างสัตว์ทุกชนิด ทำครั้งเดียว */
  zoo() {
    return this.get(0).run("zoo", null);
  }
  floor(f: FloorSettings) {
    return this.get(1).run("floor", f);
  }
  woods(f: FloorSettings) {
    return this.get(2).run("woods", f);
  }

  stop() {
    for (const e of this.team) e.stop();
  }
}
