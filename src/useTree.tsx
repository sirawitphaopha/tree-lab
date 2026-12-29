import { useCallback, useEffect, useRef, useState, type RefObject } from "react";
import { Engine, latestOnly } from "./engine/client";
import { wakeLife } from "./engine/life";
import { Painters } from "./engine/painters";
import type { BarkData, FloorKey, FloorSettings, Hello, Params, TreeData, TreeKey } from "./engine/types";
import { FIRST_LOOK, type Look } from "./scene/look";
import { TreeScene } from "./scene/TreeScene";
import { BARK_ONLY, WOODS_ONLY, WOODS_TOO } from "./ui/controls";

const STORE = "tree-lab:2";
const BARK_QUICK = 512;
const BARK_FULL = 2048;
/** หยุดเลื่อนแถบนานเท่านี้ถึงเริ่มทำงานละเอียด */
const SETTLE_MS = 350;
const settle = () => new Promise((ok) => setTimeout(ok, SETTLE_MS));

export type Stage = "loading" | "ready" | "failed";

interface Saved {
  tree: Params;
  floor: FloorSettings;
  look: Look;
}

/** ค่าที่จำไว้จากครั้งก่อน ช่องไหนเสียหรือไม่มีใช้ค่าตั้งต้น */
function remembered(hello: Hello): Saved {
  let old: Partial<Record<keyof Saved, Record<string, unknown>>> = {};
  try {
    old = JSON.parse(localStorage.getItem(STORE) ?? "{}") ?? {};
  } catch {
    // ข้อมูลเสีย เริ่มจากค่าตั้งต้น
  }
  const pick = <T extends object>(base: T, from: Record<string, unknown> = {}): T => {
    const kept = Object.entries(base).map(([k, v]) => [k, typeof from[k] === typeof v ? from[k] : v]);
    return Object.fromEntries(kept) as T;
  };
  return { tree: pick(hello.tree, old.tree), floor: pick(hello.floor, old.floor), look: pick(FIRST_LOOK, old.look) };
}

interface Push {
  tree: (p: Params) => void;
  bark: (p: Params) => void;
  floor: (f: FloorSettings) => void;
  woods: (f: FloorSettings) => void;
}

/** ต่อเครื่องปั้น (Rust) กับฉากสามมิติ และจำค่าที่ปรับไว้ */
export function useTree(canvas: RefObject<HTMLCanvasElement | null>, onGrab: () => void) {
  const [stage, setStage] = useState<Stage>("loading");
  const [error, setError] = useState("");
  const [busy, setBusy] = useState(0);
  const [params, setParams] = useState<Params | null>(null);
  const [floor, setFloor] = useState<FloorSettings | null>(null);
  const [look, setLook] = useState<Look>(FIRST_LOOK);
  const [size, setSize] = useState({ tree: 0, all: 0 });
  const scene = useRef<TreeScene | null>(null);
  const hello = useRef<Hello | null>(null);
  const bark = useRef<BarkData | null>(null);
  const push = useRef<Push | null>(null);
  const grab = useRef(onGrab);
  useEffect(() => {
    grab.current = onGrab;
  }, [onGrab]);

  useEffect(() => {
    const el = canvas.current;
    if (!el) return;
    let gone = false;
    // ปั้นต้นกับงานอื่นทำพร้อมกันคนละเธรด
    const [shaper, painters] = [new Engine(), new Painters()];
    const fail = (e: unknown) => {
      if (gone) return;
      setError(e instanceof Error ? e.message : String(e));
      setStage("failed");
    };
    const guard = <T,>(work: (p: T, stale: () => boolean) => Promise<void>) => {
      const run = latestOnly(async (p: T, stale) => {
        setBusy((n) => n + 1);
        try {
          await work(p, stale);
        } finally {
          setBusy((n) => n - 1);
        }
      });
      return (p: T) => void run(p).catch(fail);
    };
    const count = () => scene.current && setSize(scene.current.count());
    const showTree = (d: TreeData, p: Params) => {
      if (gone || !scene.current) return;
      scene.current.setTree(d, p);
      count();
    };
    /** ทรงหยาบขึ้นก่อนระหว่างเลื่อนแถบ หยุดมือแล้วค่อยเก็บละเอียด */
    const makeTree = async (p: Params, stale: () => boolean) => {
      showTree(await shaper.run("tree", { params: p, rough: true }), p);
      await settle();
      if (!stale() && !gone) showTree(await shaper.run("tree", { params: p, rough: false }), p);
    };
    const paint = async (p: Params, size: number) => {
      const d = await painters.bark(p, size);
      if (gone || !scene.current) return;
      bark.current = d;
      scene.current.setBark(d);
    };
    /** ลายหยาบมาก่อนให้เห็นผลเร็ว แล้วค่อยแทนด้วยลายเต็ม */
    const makeBark = async (p: Params, stale: () => boolean) => {
      await paint(p, BARK_QUICK);
      await settle();
      if (!stale() && !gone) await paint(p, BARK_FULL);
    };
    const makeFloor = async (f: FloorSettings) => {
      const d = await painters.floor(f);
      if (!gone) scene.current?.setFloor(d, f);
      count();
    };
    const makeWoods = async (f: FloorSettings) => {
      const d = await painters.woods(f);
      if (!gone) scene.current?.setWoods(d);
      count();
    };

    (async () => {
      const [h, nature] = await Promise.all([shaper.run("hello", null), wakeLife()]);
      if (gone) return;
      hello.current = h;
      const start = remembered(h);
      setParams(start.tree);
      setFloor(start.floor);
      setLook(start.look);
      // เริ่มทุกงานพร้อมกัน แผ่นภาพใบต้องมาก่อนถึงเปิดฉากได้
      const [tree, ground, woods] = [
        shaper.run("tree", { params: start.tree, rough: false }),
        painters.floor(start.floor),
        painters.woods(start.floor),
      ];
      const [sheet, zoo] = await Promise.all([painters.sheet(h.tree.seed), painters.zoo()]);
      if (gone) return;
      const s = new TreeScene(el, h.camera, sheet, nature, zoo, {
        grab: () => grab.current(),
        lost: () => fail(new Error("การ์ดจอหยุดแสดงผล")),
      });
      scene.current = s;
      // ช่องสำหรับตรวจงานตอนพัฒนา ไม่ติดไปกับเว็บที่ build
      if (import.meta.env.DEV) Object.assign(window, { treeScene: s });
      s.world.clocks.onAuto = (a) => setLook((old) => ({ ...old, ...a }));
      s.setLook(start.look);
      await paint(start.tree, BARK_QUICK);
      const parts = await Promise.all([tree, ground, woods]);
      if (gone) return;
      showTree(parts[0], start.tree);
      s.setFloor(parts[1], start.floor);
      s.setWoods(parts[2]);
      await s.reveal();
      if (gone) return;
      count();
      push.current = { tree: guard(makeTree), bark: guard(makeBark), floor: guard(makeFloor), woods: guard(makeWoods) };
      setStage("ready");
      if (import.meta.env.DEV && new URLSearchParams(location.search).has("check"))
        void import("./check/run").then(({ ALL_PARTS, Checker }) =>
          setTimeout(() => {
            const only = ALL_PARTS.filter((p) => p === new URLSearchParams(location.search).get("check"));
            void new Checker(s).run(only.length ? only : [...ALL_PARTS]);
          }, 4000),
        );
      push.current.bark(start.tree);
    })().catch(fail);

    return () => {
      gone = true;
      shaper.stop();
      painters.stop();
      scene.current?.stop();
      scene.current = null;
      push.current = null;
    };
  }, [canvas]);

  // จำทุกค่าไว้ใช้ครั้งหน้า เวลาเดินเองเปลี่ยนถี่จึงรอให้นิ่งก่อน
  useEffect(() => {
    // ตัวตรวจหน้าเว็บเลื่อนทุกแถบ ห้ามจำทับค่าที่ผู้ใช้ตั้ง
    if (!params || !floor || document.documentElement.dataset.checking) return;
    const t = setTimeout(() => localStorage.setItem(STORE, JSON.stringify({ tree: params, floor, look })), 500);
    return () => clearTimeout(t);
  }, [params, floor, look]);

  const setParam = useCallback(
    (key: TreeKey, v: number) => {
      if (!params) return;
      const next = { ...params, [key]: v };
      setParams(next);
      if (BARK_ONLY.has(key)) push.current?.bark(next);
      else push.current?.tree(next);
    },
    [params],
  );

  const setGround = useCallback(
    (key: FloorKey, v: number) => {
      if (!floor) return;
      const next = { ...floor, [key]: v };
      setFloor(next);
      if (!WOODS_ONLY.has(key)) push.current?.floor(next);
      if (WOODS_TOO.has(key)) push.current?.woods(next);
    },
    [floor],
  );

  const changeLook = useCallback(
    (part: Partial<Look>) => {
      const next = { ...look, ...part };
      setLook(next);
      scene.current?.setLook(next);
    },
    [look],
  );

  const reset = useCallback(() => {
    const h = hello.current;
    if (!h) return;
    setParams(h.tree);
    setFloor(h.floor);
    push.current?.tree(h.tree);
    push.current?.bark(h.tree);
    push.current?.floor(h.floor);
    push.current?.woods(h.floor);
    changeLook(FIRST_LOOK);
  }, [changeLook]);

  return {
    stage,
    error,
    busy: busy > 0,
    params,
    floor,
    look,
    size,
    scene,
    bark,
    setParam,
    setGround,
    changeLook,
    reset,
  };
}
