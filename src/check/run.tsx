import type { TreeScene } from "../scene/TreeScene";
import { CLIMATES, type Weather } from "../scene/weather";
import { gallery } from "./gallery";
import { probe, type Dark } from "./probe";
import * as suites from "./suites";

// ตัวตรวจหน้าเว็บ เปิดด้วย http://localhost:3910/?check=1 ตอนพัฒนาเท่านั้น
// ตรวจชุดเดียวใส่ชื่อชุดแทนเลขหนึ่ง เช่น ?check=gallery
// ขยับแถบจริงบนหน้าจอเหมือนคนใช้ ไม่เรียกโค้ดข้างในตรง ๆ แล้ววัดภาพที่ออกมา

export interface Fault {
  where: string;
  what: string;
}
export interface Report {
  done: boolean;
  step: string;
  checks: number;
  faults: Fault[];
  seconds: number;
  notes: string[];
}

export const rest = (ms = 0) => new Promise<void>((ok) => setTimeout(ok, ms));
export const now = () => performance.now();

/** แถบที่ต้องปั้นใหม่ เทียบเลขรุ่นของก้อนตาข่ายกับลายก่อนและหลังขยับ */
export function edition(s: TreeScene) {
  const ids: unknown[] = [];
  s.scene.traverse((o) => {
    const m = o as { geometry?: { uuid: string }; material?: { map?: { uuid: string } } };
    if (m.geometry && !("isInstancedMesh" in o)) ids.push(m.geometry.uuid, m.material?.map?.uuid);
  });
  return ids.join();
}

export type Suite =
  "prove" | "bars" | "effects" | "ends" | "skies" | "views" | "buttons" | "longRun" | "everything" | "gallery";

export class Checker {
  readonly report: Report = { done: false, step: "", checks: 0, faults: [], seconds: 0, notes: [] };
  errors: string[] = [];
  private from = now();
  private box = document.createElement("div");

  constructor(readonly s: TreeScene) {
    Object.assign(this.box.style, {
      position: "fixed",
      left: "12px",
      bottom: "44px",
      zIndex: "50",
      maxWidth: "560px",
      maxHeight: "60vh",
      overflow: "auto",
      padding: "10px 14px",
      borderRadius: "8px",
      background: "rgb(12 16 8 / .92)",
      color: "#e8e4d2",
      fontSize: "14px",
      whiteSpace: "pre-wrap",
    });
    this.box.setAttribute("data-check", "");
    document.body.append(this.box);
    const error = console.error;
    console.error = (...a: unknown[]) => {
      this.errors.push(a.map(String).join(" ").slice(0, 300));
      error(...a);
    };
    addEventListener("error", (e) => this.errors.push(e.message));
    addEventListener("unhandledrejection", (e) => this.errors.push(String(e.reason)));
  }

  say(step: string) {
    this.report.step = step;
    this.report.seconds = Math.round((now() - this.from) / 1000);
    const f = this.report.faults;
    this.box.textContent = `ตรวจหน้าเว็บ ${step}\nตรวจแล้ว ${this.report.checks} ครั้ง ใช้เวลา ${this.report.seconds} วินาที เจอผิด ${f.length} จุด${f
      .slice(-12)
      .map((x) => `\n${x.where}  ${x.what}`)
      .join("")}`;
  }

  look(where: string, dark: Dark = "day") {
    this.report.checks++;
    for (const what of [...probe(this.s, dark), ...this.errors.splice(0)]) this.report.faults.push({ where, what });
    this.say(where);
  }

  bar(key: string, section: string) {
    const box = [...document.querySelectorAll("aside section")].find(
      (e) => e.querySelector("h2")?.textContent === section,
    );
    return (box ?? document).querySelector<HTMLInputElement>(`input[data-slider="${key}"]`);
  }

  /** เลื่อนแถบเหมือนคนลาก */
  async drag(el: HTMLInputElement, v: number) {
    Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!.call(el, String(v));
    el.dispatchEvent(new Event("input", { bubbles: true }));
    await rest(12);
  }

  async changed(before: string, most = 15_000) {
    const t = now();
    while (now() - t < most) {
      if (edition(this.s) !== before) return true;
      await rest(25);
    }
    return false;
  }

  async idle(most = 40_000) {
    const t = now();
    while (now() - t < most) {
      if (!document.querySelector("main")?.innerText.includes("กำลังปั้น")) return true;
      await rest(60);
    }
    return false;
  }

  /** กลับไปค่าตั้งต้นในป่า ทุกชุดเริ่มจากจุดเดียวกัน ผลจึงเหมือนกันทุกครั้ง */
  private async fresh() {
    // แถบในหมวดที่พับไม่มีอยู่บนหน้าเลย รันชุดเดียวแล้วจะข้ามไปเงียบ ๆ จึงกางทุกหมวดก่อน
    for (const h of document.querySelectorAll<HTMLButtonElement>('aside h2 button[aria-expanded="false"]')) h.click();
    [...document.querySelectorAll<HTMLButtonElement>("aside button")]
      .find((b) => b.innerText.trim() === "คืนค่าตั้งต้น")
      ?.click();
    await rest(700);
    await this.idle();
    this.s.world.settle();
    this.s.jump("photo");
  }

  /** รันตามชุดที่ขอ ระหว่างตรวจหน้าเว็บไม่จำค่า รีเฟรชแล้วได้ค่าของผู้ใช้คืน */
  async run(parts: Suite[]) {
    document.documentElement.dataset.checking = "1";
    try {
      for (const p of parts) {
        this.say(p);
        await this.fresh();
        await (p === "gallery" ? gallery(this) : suites[p](this));
      }
    } catch (e) {
      this.report.faults.push({
        where: this.report.step,
        what: `ตัวตรวจล้ม ${e instanceof Error ? (e.stack ?? e.message) : String(e)}`,
      });
    }
    this.report.done = true;
    this.say(
      this.report.faults.length
        ? "เสร็จ มีจุดผิด"
        : `เสร็จ ผ่านหมด\n${this.report.notes.join("\n")}\nรีเฟรชหน้าเพื่อกลับไปค่าที่ตั้งไว้เดิม`,
    );
    return this.report;
  }
}

/** ค่าอากาศทุกแบบต้องตั้งครบทุกช่อง ไม่งั้นกดแล้วค่าเก่าค้าง */
export function climatesAreWhole(): string[] {
  const keys = Object.keys(CLIMATES.clear);
  return (Object.keys(CLIMATES) as Weather[]).flatMap((w) =>
    keys
      .filter((k) => typeof (CLIMATES[w] as unknown as Record<string, unknown>)[k] !== "number")
      .map((k) => `${w} ไม่มีค่า ${k}`),
  );
}

export const ALL_PARTS = [
  "prove",
  "bars",
  "effects",
  "skies",
  "views",
  "buttons",
  "gallery",
  "longRun",
  "ends",
  "everything",
] as const;
