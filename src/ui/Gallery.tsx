import { useEffect, useRef, useState } from "react";
import { pieceToGlb, saveFile } from "../scene/exportGlb";
import type { Animal } from "../engine/types";
import { BACKS, FIRST_BACK, Stand, backOf, type Back, type StandLook } from "../scene/stand";
import type { TreeScene } from "../scene/TreeScene";
import type { ViewName } from "../scene/views";
import { Chips, MainButton, PlainButton, Tick } from "./buttons";
import { GROUPS, PIECES, type Piece } from "./items";
import { Slider } from "./Slider";

const STORE = "tree-lab:gallery";
const count = new Intl.NumberFormat("en-US");

interface Kept extends Omit<StandLook, "back"> {
  open: boolean;
  key: string;
  /** ดูตัวเบาแทนตัวเต็ม */
  light: boolean;
  /** ตัวที่สุ่มได้ของแต่ละชิ้น */
  seeds: Record<string, number>;
  /** พื้นหลังของผีเสื้อ กับของอื่นทั้งหมด เลือกแยกกัน */
  backs: Record<keyof typeof FIRST_BACK, Back>;
}
const FIRST: Kept = {
  open: false,
  key: "deer-m",
  light: false,
  seeds: {},
  turn: 70,
  bright: 1,
  spin: false,
  base: true,
  backs: FIRST_BACK,
};

const SHADES = Object.entries(BACKS).map(([value, b]) => ({ value: value as Back, label: b.label }));

function remembered(): Kept {
  try {
    return { ...FIRST, ...(JSON.parse(localStorage.getItem(STORE) ?? "{}") as Partial<Kept>) };
  } catch {
    return FIRST;
  }
}
const keep = (k: Kept) => {
  // ตัวตรวจหน้าเว็บกดทุกชิ้น ห้ามจำทับชิ้นที่ผู้ใช้เปิดค้างไว้
  if (!document.documentElement.dataset.checking) localStorage.setItem(STORE, JSON.stringify(k));
};

/** รีเฟรชแล้วกลับมาที่ชิ้นเดิม แก้โมเดลไปดูไปได้ ตัวตรวจหน้าเว็บต้องเริ่มที่ป่าเสมอ */
export const galleryWasOpen = () => remembered().open && !new URLSearchParams(location.search).has("check");

/** ภาพเล็กที่วาดแล้ว ปิดเปิดหน้านี้ไม่ต้องวาดใหม่ รีเฟรชแล้ววาดจากโมเดลล่าสุด */
const thumbs = new Map<string, string>();

interface Props {
  scene: TreeScene;
  onClose: () => void;
  onFollow: (a: Animal) => void;
  onGo: (v: ViewName) => void;
}

/** ของในป่าทีละชิ้น รายชื่อซ้าย ชิ้นที่เลือกอยู่กลางจอ */
export function Gallery({ scene, onClose, onFollow, onGo }: Props) {
  const canvas = useRef<HTMLCanvasElement>(null);
  const stand = useRef<Stand | null>(null);
  const shown = useRef("");
  const [k, setKept] = useState<Kept>(() => ({ ...remembered(), open: true }));
  const [act, setAct] = useState(0);
  /** ชิ้นที่ขึ้นแท่นแล้ว กับจำนวนสามเหลี่ยมของมัน */
  const [made, setMade] = useState({ id: "", triangles: 0 });
  const [note, setNote] = useState("");
  const [saving, setSaving] = useState(false);
  const [, redraw] = useState(0);
  const piece = PIECES.find((p) => p.key === k.key) ?? PIECES[0]!;
  const group = GROUPS.find((g) => g.pieces.includes(piece));
  const seed = k.seeds[piece.key] ?? 1;
  const modeled = piece.source.from === "file";
  const light = modeled && k.light;
  const kind = backOf(piece);
  const back = k.backs[kind];
  const id = `${piece.key}:${seed}:${light}`;
  const started = made.id === id;

  const change = (part: Partial<Kept>) => setKept((old) => ({ ...old, ...part }));
  const leave = () => {
    keep({ ...k, open: false });
    onClose();
  };
  const pick = (p: Piece) => {
    setAct(0);
    setNote("");
    change({ key: p.key });
  };

  // ป่าใหญ่พักวาดระหว่างหน้านี้เปิด การ์ดจอทำงานให้ชิ้นเดียวเต็มที่
  useEffect(() => {
    if (!canvas.current) return;
    scene.pause(true);
    let s: Stand;
    try {
      s = stand.current = new Stand(canvas.current, scene);
    } catch (e) {
      queueMicrotask(() => setNote(`เปิดแท่นวางไม่ได้ ${e instanceof Error ? e.message : String(e)}`));
      return () => scene.pause(false);
    }
    return () => {
      stand.current = null;
      s.stop();
      scene.pause(false);
    };
  }, [scene]);

  useEffect(() => {
    const s = stand.current;
    if (!s) return;
    // สุ่มตัวใหม่ของชิ้นเดิม กล้องอยู่ที่เดิมจะได้เทียบกันได้
    const same = shown.current === piece.key;
    shown.current = piece.key;
    s.show(piece, seed, same, light)
      .then((triangles) => triangles !== null && setMade({ id, triangles }))
      .catch((e: unknown) => setNote(`ปั้น${piece.label}ไม่สำเร็จ ${e instanceof Error ? e.message : String(e)}`));
  }, [scene, piece, seed, light, id]);

  const aloft = piece.acts?.find((a) => a.value === act)?.aloft ?? false;
  useEffect(() => stand.current?.setAct(act, aloft), [scene, act, aloft]);
  useEffect(() => stand.current?.setLook({ ...k, back }), [scene, k, back]);
  useEffect(() => keep(k), [k]);

  // ภาพเล็กวาดทีละชิ้นหลังชิ้นใหญ่ขึ้นแล้ว
  const any = made.id !== "";
  const drawing = useRef(false);
  useEffect(() => {
    const s = stand.current;
    if (!s || !any || drawing.current) return;
    drawing.current = true;
    void (async () => {
      for (const p of PIECES) {
        if (thumbs.has(p.key)) continue;
        if (stand.current !== s) return;
        try {
          const url = await s.thumbnail(p);
          if (url) thumbs.set(p.key, url);
          redraw((n) => n + 1);
        } catch {
          // ชิ้นที่ปั้นไม่ได้เหลือแต่ชื่อ เลือกแล้วหน้าจอบอกเหตุผล
        }
        await new Promise((ok) => setTimeout(ok));
      }
    })();
  }, [any]);

  const save = async () => {
    const file = stand.current?.forFile();
    if (!file) return;
    setSaving(true);
    try {
      const data = await pieceToGlb(file);
      const name = `${piece.key}${piece.varied && seed > 1 ? `-${seed}` : ""}${light ? "-light" : ""}.glb`;
      saveFile(data, name, "model/gltf-binary");
      setNote(`สร้าง ${name} ขนาด ${size(data.byteLength)} แล้ว`);
    } catch (e) {
      setNote(`สร้างไฟล์ไม่สำเร็จ ${e instanceof Error ? e.message : String(e)}`);
    } finally {
      setSaving(false);
    }
  };
  const visit = () => {
    leave();
    if (piece.source.from === "animal") onFollow(piece.source.kind);
    else onGo(piece.home);
  };
  const flat = piece.source.from === "bug";

  return (
    <div className="fixed inset-0 z-10 flex flex-col bg-night max-lg:overflow-y-auto" data-gallery>
      <header className="flex shrink-0 items-center gap-4 border-b border-line bg-panel px-5 py-3">
        <PlainButton onClick={leave}>กลับเข้าป่า</PlainButton>
        <h1 className="m-0 text-[20px] font-semibold text-bark">ของในป่า</h1>
        <span className="text-soft">{PIECES.length} ชิ้น</span>
      </header>
      <div className="min-h-0 flex-1 max-lg:contents lg:grid lg:grid-cols-[300px_minmax(0,1fr)_300px] 2xl:grid-cols-[440px_minmax(0,1fr)_340px]">
        <main
          style={{ background: BACKS[back].color, color: BACKS[back].dim }}
          className="relative min-h-0 min-w-0 max-lg:sticky max-lg:top-0 max-lg:z-1 max-lg:h-[44dvh] max-lg:shrink-0 lg:order-2"
        >
          <canvas
            ref={canvas}
            className="absolute inset-0 block size-full cursor-grab touch-none active:cursor-grabbing"
            aria-label={`${piece.label} สามมิติ ลากเพื่อหมุน`}
          />
          {!started && (
            <p role="status" className="absolute inset-x-0 top-1/2 m-0 text-center">
              กำลังปั้น{piece.label}
            </p>
          )}
          <p className="pointer-events-none absolute bottom-3 left-4 m-0 text-[13px]">ลากซ้ายหมุน ลากขวาเลื่อน ล้อเมาส์ซูม</p>
        </main>
        <aside
          className="flex flex-col gap-4 bg-panel p-5 max-lg:shrink-0 max-lg:border-t max-lg:border-line lg:order-3 lg:min-h-0 lg:overflow-y-auto lg:border-l lg:border-line"
          aria-label="ชิ้นที่เลือก"
        >
          <div>
            <h2 className="m-0 text-[22px] font-semibold">{piece.label}</h2>
            <p className="m-0 text-soft">{group?.title}</p>
            {piece.species && (
              <div className="mt-3 grid gap-0.5 text-[14px]">
                <p className="m-0 text-[16px] text-bark italic">{piece.species.latin}</p>
                <p className="m-0">{[piece.species.thai, piece.species.english].filter(Boolean).join(" · ")}</p>
                <p className="m-0 text-soft">{piece.species.range}</p>
              </div>
            )}
          </div>
          <div className="flex justify-between border-y border-line py-2">
            <span className="text-soft">สามเหลี่ยม</span>
            <span className="tabular-nums">{started ? count.format(made.triangles) : "กำลังนับ"}</span>
          </div>
          {piece.acts && <Chips label="ท่าทาง" value={act} options={piece.acts} onChange={setAct} />}
          {piece.varied && (
            <PlainButton onClick={() => change({ seeds: { ...k.seeds, [piece.key]: seed + 1 } })}>
              สุ่มตัวอื่นของชนิดนี้
            </PlainButton>
          )}
          <div className="grid gap-1">
            <Tick label="หมุนเอง" on={k.spin} onChange={(spin) => change({ spin })} />
            {modeled && <Tick label="ตัวเบา ใช้ตอนอยู่ไกล" on={k.light} onChange={(light) => change({ light })} />}
            {piece.perched && <Tick label="แสดงกิ่งที่เกาะ" on={k.base} onChange={(base) => change({ base })} />}
          </div>
          <Slider
            name="stand-turn"
            label="ทิศแสง"
            min={-180}
            max={180}
            step={1}
            value={k.turn}
            text={`${k.turn}°`}
            onChange={(turn) => change({ turn })}
          />
          <Slider
            name="stand-bright"
            label="ความสว่าง"
            min={0}
            max={2}
            step={0.02}
            value={k.bright}
            text={`${Math.round(k.bright * 100)}%`}
            onChange={(bright) => change({ bright })}
          />
          <div className="grid gap-2">
            <span>{modeled ? "พื้นหลังของผีเสื้อ" : "พื้นหลัง"}</span>
            <Chips
              label="พื้นหลัง"
              value={back}
              options={SHADES}
              onChange={(b) => change({ backs: { ...k.backs, [kind]: b } })}
            />
          </div>
          <div className="mt-auto grid gap-2.5">
            <MainButton onClick={visit}>{piece.source.from === "animal" ? "ตามดูตัวจริงในป่า" : "ไปดูในป่า"}</MainButton>
            <PlainButton onClick={() => void save()} disabled={flat || saving || !started}>
              {saving ? "กำลังสร้างไฟล์" : "บันทึกชิ้นนี้ .glb"}
            </PlainButton>
            <p role="status" className="m-0 min-h-[1.6em] text-[13px] text-soft">
              {flat ? "ตัวนี้ยังเป็นแผ่นภาพ ไม่มีโมเดลให้บันทึก" : note}
            </p>
          </div>
        </aside>
        <nav
          className="scroll-thin bg-panel px-4 pb-4 max-lg:shrink-0 lg:order-1 lg:min-h-0 lg:overflow-y-auto lg:border-r lg:border-line"
          aria-label="รายชื่อของในป่า"
        >
          {GROUPS.map((g) => (
            <section key={g.title}>
              <h2 className="mt-4 mb-2 text-[15px] font-semibold text-bark">
                {g.title} <span className="font-normal text-soft">{g.pieces.length}</span>
              </h2>
              <div className="grid grid-cols-[repeat(auto-fill,minmax(88px,1fr))] gap-1.5">
                {g.pieces.map((p) => (
                  <Card key={p.key} piece={p} on={p === piece} image={thumbs.get(p.key)} onPick={pick} />
                ))}
              </div>
            </section>
          ))}
        </nav>
      </div>
    </div>
  );
}

function Card({ piece, on, image, onPick }: { piece: Piece; on: boolean; image?: string; onPick: (p: Piece) => void }) {
  const me = useRef<HTMLButtonElement>(null);
  // เปิดหน้ามาแล้วเห็นชิ้นที่เลือกค้างไว้ทันที จอแคบเลื่อนทั้งหน้าจึงไม่ทำ หัวหน้าเว็บจะหลุดจอ
  useEffect(() => {
    if (on && matchMedia("(min-width: 64rem)").matches) me.current?.scrollIntoView({ block: "nearest" });
  }, [on]);
  return (
    <button
      ref={me}
      type="button"
      data-piece={piece.key}
      aria-pressed={on}
      onClick={() => onPick(piece)}
      className={`cursor-pointer overflow-hidden rounded-md border p-0 text-left transition-colors ${
        on
          ? "border-bark bg-[#4a4128] hover:bg-[#57492b]"
          : "border-line bg-raised hover:border-bark-deep hover:bg-[#35402a]"
      }`}
    >
      {image ? (
        <img src={image} alt="" className="block aspect-square w-full" />
      ) : (
        <span className="block aspect-square w-full animate-pulse bg-[#2b3420] motion-reduce:animate-none" />
      )}
      <span className="block px-1.5 py-1 text-[13px] leading-snug">{piece.label}</span>
    </button>
  );
}

const size = (bytes: number) =>
  bytes < 1048576 ? `${Math.ceil(bytes / 1024)} KB` : `${(bytes / 1048576).toFixed(1)} MB`;
