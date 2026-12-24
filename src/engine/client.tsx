import type { JobName, Jobs, Reply } from "./types";

/** เครื่องปั้นหนึ่งตัวในเธรดแยก หน้าเว็บจึงหมุนได้ลื่นระหว่างที่คำนวณ */
export class Engine {
  private worker = new Worker(new URL("./worker.tsx", import.meta.url), { type: "module" });
  private waiting = new Map<number, { ok: (v: never) => void; bad: (e: Error) => void }>();
  private last = 0;

  constructor() {
    this.worker.onmessage = (e: MessageEvent<Reply>) => {
      const w = this.waiting.get(e.data.id);
      this.waiting.delete(e.data.id);
      if (e.data.error === undefined) w?.ok(e.data.give as never);
      else w?.bad(new Error(e.data.error));
    };
    this.worker.onerror = (e) => {
      for (const w of this.waiting.values()) w.bad(new Error(e.message || "เครื่องปั้นหยุดทำงาน"));
      this.waiting.clear();
    };
  }

  run<K extends JobName>(job: K, ask: Jobs[K]["ask"]): Promise<Jobs[K]["give"]> {
    const id = ++this.last;
    return new Promise((ok, bad) => {
      this.waiting.set(id, { ok, bad });
      this.worker.postMessage({ id, job, ask });
    });
  }

  stop() {
    this.worker.terminate();
  }
}

/** ทำทีละงาน ระหว่างทำมีค่าใหม่เข้ามากี่ครั้งก็เก็บแค่ค่าล่าสุด stale บอกว่ามีค่าใหม่รออยู่ไหม */
export function latestOnly<T>(work: (v: T, stale: () => boolean) => Promise<void>) {
  let busy = false;
  let next: { v: T } | null = null;
  return async function push(v: T) {
    next = { v };
    if (busy) return;
    busy = true;
    try {
      while (next) {
        const now: { v: T } = next;
        next = null;
        await work(now.v, () => next !== null);
      }
    } finally {
      busy = false;
    }
  };
}
