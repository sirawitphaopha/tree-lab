import { useCallback, useRef, useState } from "react";
import { saveFile, treeToGlb } from "./scene/exportGlb";
import type { Animal } from "./engine/types";
import type { Look } from "./scene/look";
import type { ViewName } from "./scene/views";
import { LIVING } from "./ui/controls";
import { Gallery, galleryWasOpen } from "./ui/Gallery";
import { Fps } from "./ui/Fps";
import { Panel } from "./ui/Panel";
import { ViewBar } from "./ui/ViewBar";
import { useTree } from "./useTree";

const count = new Intl.NumberFormat("en-US");

export function App() {
  const canvas = useRef<HTMLCanvasElement>(null);
  const [photo, setPhoto] = useState(0);
  const [saving, setSaving] = useState(false);
  const [note, setNote] = useState("");
  // ภาพต้นฉบับตรงกับโมเดลเฉพาะมุมกล้องเดิม หมุนเมื่อไหร่จึงเก็บภาพออก
  const hidePhoto = useCallback(() => setPhoto(0), []);
  const t = useTree(canvas, hidePhoto);

  const [hint, setHint] = useState("");
  const [gallery, setGallery] = useState(galleryWasOpen);

  const go = (v: ViewName) => {
    setHint("");
    if (v !== "photo") setPhoto(0);
    t.scene.current?.go(v);
  };
  const follow = (a: Animal) => {
    setPhoto(0);
    const found = t.scene.current?.follow(a) ?? false;
    setHint(found ? "" : whyMissing(a, t.look));
  };
  const comparePhoto = (v: number) => {
    setPhoto(v);
    if (v > 0 && photo === 0) {
      t.changeLook({ spin: false });
      t.scene.current?.go("photo");
    }
  };

  const save = async (work: () => Promise<string>) => {
    setSaving(true);
    setNote("");
    try {
      setNote(await work());
    } catch (e) {
      setNote(`สร้างไฟล์ไม่สำเร็จ ${e instanceof Error ? e.message : String(e)}`);
    } finally {
      setSaving(false);
    }
  };
  const saveTree = () =>
    save(async () => {
      const s = t.scene.current;
      if (!s) throw new Error("ต้นไม้ยังไม่พร้อม");
      const file = await treeToGlb(s.tree);
      saveFile(file, "forest-tree.glb", "model/gltf-binary");
      return `สร้าง forest-tree.glb ขนาด ${(file.byteLength / 1048576).toFixed(1)} MB แล้ว`;
    });
  const saveBark = () =>
    save(async () => {
      const b = t.bark.current;
      if (!b) throw new Error("ลายเปลือกยังไม่พร้อม");
      for (const [name, data] of [
        ["bark-color.png", b.color],
        ["bark-normal.png", b.normal],
        ["bark-surface.png", b.surface],
      ] as const) {
        const c = new OffscreenCanvas(b.size, b.size);
        c.getContext("2d")?.putImageData(new ImageData(new Uint8ClampedArray(data), b.size, b.size), 0, 0);
        saveFile(await c.convertToBlob({ type: "image/png" }), name, "image/png");
      }
      return "สร้างลายเปลือก 3 ภาพแล้ว สี ผิวนูน และความด้าน";
    });

  return (
    <div className="grid h-dvh grid-cols-1 grid-rows-[minmax(0,58fr)_minmax(0,42fr)] lg:grid-cols-[minmax(0,1fr)_340px] lg:grid-rows-1">
      <main className="relative min-h-0 min-w-0 overflow-hidden">
        <canvas
          ref={canvas}
          className="block size-full cursor-grab touch-none active:cursor-grabbing"
          aria-label="ต้นไม้สามมิติ ลากเพื่อหมุน"
        />
        {t.look.place === "forest" && <div className="vignette pointer-events-none absolute inset-0" />}
        {photo > 0 && (
          <img
            src={`${import.meta.env.BASE_URL}reference.jpg`}
            alt="ภาพต้นฉบับ"
            style={{ opacity: photo }}
            className="pointer-events-none absolute inset-0 size-full object-contain"
          />
        )}
        {t.stage === "ready" && (
          <ViewBar
            photo={photo}
            onPhoto={comparePhoto}
            onGo={go}
            onFollow={follow}
            sound={t.look.sound}
            onSound={(sound) => t.changeLook({ sound })}
            hint={hint}
          >
            <GalleryButton onClick={() => setGallery(true)} />
            {t.look.fps && <Fps scene={t.scene} />}
          </ViewBar>
        )}
        {t.stage !== "ready" && <Waiting failed={t.stage === "failed"} error={t.error} />}
        <div className="pointer-events-none absolute inset-x-0 bottom-0 flex flex-wrap justify-between gap-x-6 p-3 text-[13px] text-ink/80 [text-shadow:0_1px_3px_#000]">
          <span>ลากซ้ายหมุน ลากขวาเลื่อน ล้อเมาส์ซูม</span>
          <span className="tabular-nums">
            {t.busy ? "กำลังปั้น" : `ต้นไม้ ${count.format(t.size.tree)} ทั้งป่า ${count.format(t.size.all)} สามเหลี่ยม`}
          </span>
        </div>
      </main>
      {t.params && t.floor ? (
        <Panel
          params={t.params}
          floor={t.floor}
          look={t.look}
          ready={t.stage === "ready"}
          saving={saving}
          note={note}
          onParam={t.setParam}
          onFloor={t.setGround}
          onLook={t.changeLook}
          onReset={t.reset}
          onSave={saveTree}
          onSaveBark={saveBark}
        />
      ) : (
        <aside className="border-line bg-panel max-lg:border-t lg:border-l" />
      )}
      {gallery && t.stage === "ready" && t.scene.current && (
        <Gallery scene={t.scene.current} onClose={() => setGallery(false)} onFollow={follow} onGo={go} />
      )}
    </div>
  );
}

function GalleryButton({ onClick }: { onClick: () => void }) {
  return (
    <button
      type="button"
      onClick={onClick}
      className="min-h-10 shrink-0 cursor-pointer rounded-md border border-bark bg-bark px-3 text-[14px] font-semibold whitespace-nowrap text-night transition-colors hover:bg-[#dcbd86]"
    >
      ของในป่า
    </button>
  );
}

/** บอกว่าทำไมไม่มีสัตว์ให้ตาม */
function whyMissing(a: Animal, l: Look): string {
  const name = LIVING.find((r) => r.key === HERD[a])?.label ?? "สัตว์";
  if (l.place === "studio") return `ฉากพื้นเรียบไม่มี${name} เลือกฉากในป่าก่อน`;
  if (l[HERD[a]] < 0.05) return `ตั้งจำนวน${name}ไว้ที่ 0% เลื่อนแถบในหมวดสัตว์ขึ้นก่อน`;
  return `${name}กลับโพรงแล้ว ออกมาตอนกลางวันที่ฝนไม่หนัก`;
}
const HERD = {
  deer: "deer",
  rabbit: "rabbits",
  hedgehog: "hedgehogs",
  squirrel: "squirrels",
  bird: "birds",
} as const satisfies Record<Animal, keyof Look>;

function Waiting({ failed, error }: { failed: boolean; error: string }) {
  return (
    <div className="absolute inset-0 grid place-content-center gap-1 bg-night text-center" role="status">
      <p className="m-0 text-[18px] text-bark">{failed ? "เปิดป่าไม่สำเร็จ" : "กำลังปลูกป่า"}</p>
      <p className="m-0 text-soft">
        {failed ? `${error} รีเฟรชหน้าเพื่อเริ่มใหม่` : "วางกิ่งตามภาพ ปลูกพื้นป่า สานรังนก และปลุกแมลง"}
      </p>
    </div>
  );
}
