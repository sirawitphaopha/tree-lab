import { useState, type ReactNode } from "react";
import type { FloorKey, FloorSettings, Params, TreeKey } from "../engine/types";
import type { Look } from "../scene/look";
import { CLIMATES, type Weather } from "../scene/weather";
import {
  AIR,
  BARK,
  FLOOR,
  GROWTH,
  HOURS,
  LEAVES,
  LIVING,
  SEASON,
  SEASONS,
  SHAPE,
  SOUND,
  TIME,
  VIEW,
  WEATHERS,
  type LookKey,
  type Range,
} from "./controls";
import { Chips, Choice, MainButton, PlainButton, Tick } from "./buttons";
import { Slider } from "./Slider";

interface Props {
  params: Params;
  floor: FloorSettings;
  look: Look;
  /** ต้นไม้ปั้นเสร็จแล้ว บันทึกได้ */
  ready: boolean;
  saving: boolean;
  note: string;
  onParam: (key: TreeKey, v: number) => void;
  onFloor: (key: FloorKey, v: number) => void;
  onLook: (part: Partial<Look>) => void;
  onReset: () => void;
  onSave: () => void;
  onSaveBark: () => void;
}

/** ใกล้เวลาในปุ่มไม่เกินสิบห้านาทีถือว่าเลือกปุ่มนั้นอยู่ */
const atHour = (hour: number) => HOURS.find((h) => Math.abs(h.value - hour) < 0.25)?.value ?? -1;

export function Panel(p: Props) {
  const list = <K extends string>(ranges: Range<K>[], values: Record<K, number>, set: (key: K, v: number) => void) =>
    ranges.map(({ key, show, ...r }) => (
      <Slider key={key} name={key} {...r} value={values[key]} text={show(values[key])} onChange={(v) => set(key, v)} />
    ));
  const setLook = (key: LookKey, v: number) => p.onLook({ [key]: v });
  const weather = (w: Weather) => p.onLook({ weather: w, ...CLIMATES[w] });
  // กดหนาวแล้วหิมะตกเลย กดฤดูอื่นหิมะหยุดและละลาย
  const season = (at: number) => {
    const next: Weather | null = at === 3 ? "snow" : p.look.weather === "snow" ? "clear" : null;
    p.onLook({ season: at, ...(next && { weather: next, ...CLIMATES[next] }) });
  };

  return (
    <aside className="flex min-h-0 flex-col border-line bg-panel max-lg:border-t lg:border-l" aria-label="แถบปรับค่าป่า">
      <div className="scroll-thin min-h-0 flex-1 overflow-y-auto">
        <Section title="เวลาและท้องฟ้า" open>
          <Chips label="ช่วงเวลา" value={atHour(p.look.hour)} options={HOURS} onChange={(hour) => p.onLook({ hour })} />
          <Tick label="เวลาเดินเอง" on={p.look.clockRuns} onChange={(clockRuns) => p.onLook({ clockRuns })} />
          {list(TIME, p.look, setLook)}
        </Section>
        <Section title="ฤดู" open>
          <Chips
            label="ฤดู"
            value={SEASONS.find((s) => Math.abs(s.value - (p.look.season % 4)) < 0.06)?.value ?? -1}
            options={SEASONS}
            onChange={season}
          />
          <Tick label="ฤดูเปลี่ยนเอง" on={p.look.seasonRuns} onChange={(seasonRuns) => p.onLook({ seasonRuns })} />
          {list(SEASON, p.look, setLook)}
        </Section>
        <Section title="สภาพอากาศ" open>
          <Chips label="สภาพอากาศ" value={p.look.weather} options={WEATHERS} onChange={weather} />
          <Tick label="อากาศเปลี่ยนเอง" on={p.look.weatherRuns} onChange={(weatherRuns) => p.onLook({ weatherRuns })} />
          {list(AIR, p.look, setLook)}
        </Section>
        <Section title="เสียง">
          <Tick label="เปิดเสียงป่า" on={p.look.sound} onChange={(sound) => p.onLook({ sound })} />
          {list(SOUND, p.look, setLook)}
        </Section>
        <Section title="สัตว์ แมลง และของที่ปลิว">{list(LIVING, p.look, setLook)}</Section>
        <Section title="ทรงต้น">
          {list(SHAPE, p.params, p.onParam)}
          <PlainButton onClick={() => p.onParam("seed", 1 + Math.floor(Math.random() * 99_999))}>
            สุ่มกิ่งเล็กและใบใหม่
          </PlainButton>
        </Section>
        <Section title="เปลือกไม้">{list(BARK, p.params, p.onParam)}</Section>
        <Section title="ใบ">{list(LEAVES, p.params, p.onParam)}</Section>
        <Section title="ของที่ขึ้นบนต้น">{list(GROWTH, p.params, p.onParam)}</Section>
        <Section title="พื้นป่า">
          {list(FLOOR, p.floor, p.onFloor)}
          <PlainButton onClick={() => p.onFloor("seed", 1 + Math.floor(Math.random() * 99_999))}>สุ่มพื้นป่าใหม่</PlainButton>
        </Section>
        <Section title="ฉาก">
          <Choice
            label="ฉาก"
            value={p.look.place}
            options={[
              { value: "forest", label: "ในป่า" },
              { value: "studio", label: "พื้นเรียบ" },
            ]}
            onChange={(place) => p.onLook({ place })}
          />
          {list(VIEW, p.look, setLook)}
          <div className="flex flex-wrap gap-x-6">
            <Tick label="แสดงพื้นป่า" on={p.look.ground} onChange={(ground) => p.onLook({ ground })} />
            <Tick label="หมุนเอง" on={p.look.spin} onChange={(spin) => p.onLook({ spin })} />
            <Tick label="แสดง FPS" on={p.look.fps} onChange={(fps) => p.onLook({ fps })} />
          </div>
        </Section>
      </div>
      <div className="grid gap-2.5 border-t border-line px-5 py-4">
        <MainButton onClick={p.onSave} disabled={p.saving || !p.ready}>
          {p.saving ? "กำลังสร้างไฟล์" : "บันทึกต้นไม้ .glb"}
        </MainButton>
        <div className="grid grid-cols-2 gap-2.5">
          <PlainButton onClick={p.onSaveBark} disabled={p.saving || !p.ready}>
            บันทึกลายเปลือก
          </PlainButton>
          <PlainButton onClick={p.onReset}>คืนค่าตั้งต้น</PlainButton>
        </div>
        <p role="status" className="min-h-[1.6em] text-[13px] text-soft">
          {p.note}
        </p>
      </div>
    </aside>
  );
}

/** หมวดที่พับเก็บได้ */
function Section({ title, open = false, children }: { title: string; open?: boolean; children: ReactNode }) {
  const [on, setOn] = useState(open);
  return (
    <section className="border-b border-line/70 last:border-b-0">
      <h2 className="m-0">
        <button
          type="button"
          aria-expanded={on}
          onClick={() => setOn(!on)}
          className="flex min-h-12 w-full cursor-pointer items-center justify-between px-5 text-left text-[16px] font-semibold text-bark transition-colors hover:bg-raised hover:text-[#e3c48c]"
        >
          {title}
          <svg
            width="16"
            height="16"
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            strokeWidth="2.5"
            aria-hidden="true"
            className={`transition-transform ${on ? "rotate-180" : ""}`}
          >
            <path d="M6 9l6 6 6-6" />
          </svg>
        </button>
      </h2>
      {on && <div className="grid gap-3 px-5 pt-1 pb-5">{children}</div>}
    </section>
  );
}
