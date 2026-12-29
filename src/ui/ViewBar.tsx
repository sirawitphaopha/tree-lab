import type { ReactNode } from "react";
import type { ViewName } from "../scene/views";
import type { Animal } from "../engine/types";
import { FOLLOWS, VIEWS } from "./controls";

interface Props {
  /** ความชัดของภาพต้นฉบับที่วางทับ 0 คือไม่แสดง */
  photo: number;
  onPhoto: (v: number) => void;
  onGo: (v: ViewName) => void;
  onFollow: (a: Animal) => void;
  sound: boolean;
  onSound: (on: boolean) => void;
  /** เหตุผลที่ปุ่มล่าสุดทำไม่ได้ อยู่จนกว่าจะกดปุ่มอื่น */
  hint: string;
  /** ของที่อยู่มุมขวาบน */
  children?: ReactNode;
}

const CHIP =
  "min-h-10 shrink-0 cursor-pointer rounded-md border px-3 text-[14px] whitespace-nowrap transition-colors backdrop-blur-sm";
const OFF = "border-line bg-night/75 text-ink hover:border-bark-deep hover:bg-[#2b3420]";
const ON = "border-bark bg-bark text-night hover:bg-[#dcbd86]";

/** ปุ่มเลือกมุมมอง กับแถบวางภาพต้นฉบับทับเพื่อเทียบ */
export function ViewBar({ photo, onPhoto, onGo, onFollow, sound, onSound, hint, children }: Props) {
  return (
    <div className="absolute inset-x-0 top-0 flex items-start gap-2 p-3">
      <div className="min-w-0 flex-1">
        {/* จอแคบเหลือแถวเดียวเลื่อนข้าง ไม่บังภาพ */}
        <div className="scroll-thin flex items-center gap-2 max-lg:overflow-x-auto max-lg:pb-1 lg:flex-wrap">
          {VIEWS.map((v) => (
            <button key={v.value} type="button" className={`${CHIP} ${OFF}`} onClick={() => onGo(v.value)}>
              {v.label}
            </button>
          ))}
          {FOLLOWS.map((f) => (
            <button key={f.value} type="button" className={`${CHIP} ${OFF}`} onClick={() => onFollow(f.value)}>
              {f.label}
            </button>
          ))}
          <button
            type="button"
            aria-pressed={sound}
            className={`${CHIP} ${OFF} inline-flex items-center gap-2`}
            onClick={() => onSound(!sound)}
          >
            <svg
              width="18"
              height="18"
              viewBox="0 0 24 24"
              fill="none"
              stroke="currentColor"
              strokeWidth="2"
              strokeLinecap="round"
              strokeLinejoin="round"
              aria-hidden="true"
            >
              <path d="M4 9v6h4l5 4V5L8 9H4z" />
              {sound ? (
                <path d="M16.5 8.5a5 5 0 0 1 0 7M19 6a8.5 8.5 0 0 1 0 12" />
              ) : (
                <path d="M17 9.5l5 5M22 9.5l-5 5" />
              )}
            </svg>
            {sound ? "เสียงเปิด" : "เสียงปิด"}
          </button>
          <button
            type="button"
            aria-pressed={photo > 0}
            className={`${CHIP} ${photo > 0 ? ON : OFF}`}
            onClick={() => onPhoto(photo > 0 ? 0 : 0.5)}
          >
            เทียบภาพต้นฉบับ
          </button>
          {photo > 0 && (
            <label className="flex min-h-10 shrink-0 items-center gap-3 rounded-md border border-line bg-night/75 px-3 text-[14px] backdrop-blur-sm">
              ความชัดของภาพ
              <input
                type="range"
                className="slide !w-36"
                style={{ ["--at" as string]: `${photo * 100}%` }}
                min={0.05}
                max={1}
                step={0.05}
                value={photo}
                onChange={(e) => onPhoto(e.currentTarget.valueAsNumber)}
              />
            </label>
          )}
        </div>
        {hint && (
          <p role="status" className="mt-2 mb-0">
            <span className="inline-block rounded-md border border-bark-deep bg-night/85 px-3 py-2 text-[14px] text-ink backdrop-blur-sm">
              {hint}
            </span>
          </p>
        )}
      </div>
      {children}
    </div>
  );
}
