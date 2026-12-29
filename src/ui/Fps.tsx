import { useEffect, useState, type RefObject } from "react";
import type { TreeScene } from "../scene/TreeScene";

/** นับใหม่ทุกเท่านี้ ถี่กว่านี้ตัวเลขกระพริบจนอ่านไม่ทัน */
const EVERY_MS = 500;

/** จำนวนภาพที่ฉากวาดจริงในหนึ่งวินาที แยกเป็นชิ้นของตัวเองจะได้ไม่ปลุกทั้งหน้าให้วาดใหม่ */
export function Fps({ scene }: { scene: RefObject<TreeScene | null> }) {
  const [fps, setFps] = useState<number | null>(null);
  useEffect(() => {
    let [frames, at] = [scene.current?.frames ?? 0, performance.now()];
    const timer = setInterval(() => {
      const [n, now] = [scene.current?.frames ?? 0, performance.now()];
      setFps(Math.round(((n - frames) * 1000) / (now - at)));
      [frames, at] = [n, now];
    }, EVERY_MS);
    return () => clearInterval(timer);
  }, [scene]);
  return (
    <span className="inline-flex min-h-10 min-w-20 shrink-0 items-center justify-center rounded-md border border-line bg-night/75 px-3 text-[14px] font-semibold text-bark tabular-nums backdrop-blur-sm">
      {fps ?? "–"} FPS
    </span>
  );
}
