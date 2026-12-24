import type { ReactNode } from "react";

interface PlainProps {
  children: ReactNode;
  onClick: () => void;
  disabled?: boolean;
}

/** ปุ่มรอง พื้นเข้ม ชี้แล้วสว่างขึ้นในโทนเดียวกัน */
export function PlainButton({ children, onClick, disabled }: PlainProps) {
  return (
    <button
      type="button"
      onClick={onClick}
      disabled={disabled}
      className="min-h-10 cursor-pointer rounded-md border border-line bg-raised px-3 text-[14px] text-ink transition-colors hover:border-bark-deep hover:bg-[#35402a] disabled:cursor-not-allowed disabled:text-soft/60 disabled:hover:border-line disabled:hover:bg-[#2c3422]"
    >
      {children}
    </button>
  );
}

/** ปุ่มหลัก สีเปลือกไม้ */
export function MainButton({ children, onClick, disabled }: PlainProps) {
  return (
    <button
      type="button"
      onClick={onClick}
      disabled={disabled}
      className="min-h-11 w-full cursor-pointer rounded-md bg-bark px-4 font-semibold text-night transition-colors hover:bg-[#dcbd86] disabled:cursor-not-allowed disabled:bg-[#6d5d3f] disabled:text-[#d8cba9] disabled:hover:bg-[#75653f]"
    >
      {children}
    </button>
  );
}

interface ChoiceProps<T extends string> {
  label: string;
  value: T;
  options: { value: T; label: string }[];
  onChange: (v: T) => void;
}

/** เลือกหนึ่งอย่างจากไม่กี่อย่าง */
export function Choice<T extends string>({ label, value, options, onChange }: ChoiceProps<T>) {
  return (
    <div role="radiogroup" aria-label={label} className="grid auto-cols-fr grid-flow-col gap-1 rounded-md bg-night p-1">
      {options.map((o) => {
        const on = o.value === value;
        return (
          <button
            key={o.value}
            type="button"
            role="radio"
            aria-checked={on}
            onClick={() => onChange(o.value)}
            className={`min-h-9 cursor-pointer rounded px-2 text-[14px] transition-colors ${
              on ? "bg-bark text-night hover:bg-[#dcbd86]" : "text-soft hover:bg-raised hover:text-ink"
            }`}
          >
            {o.label}
          </button>
        );
      })}
    </div>
  );
}

interface ChipsProps<T extends string | number> {
  label: string;
  value: T;
  options: { value: T; label: string }[];
  onChange: (v: T) => void;
}

/** ปุ่มเลือกหลายปุ่มที่ขึ้นบรรทัดใหม่ได้ */
export function Chips<T extends string | number>({ label, value, options, onChange }: ChipsProps<T>) {
  return (
    <div role="group" aria-label={label} className="flex flex-wrap gap-2">
      {options.map((o) => {
        const on = o.value === value;
        return (
          <button
            key={o.value}
            type="button"
            aria-pressed={on}
            onClick={() => onChange(o.value)}
            className={`min-h-9 cursor-pointer rounded-md border px-3 text-[14px] transition-colors ${
              on
                ? "border-bark bg-bark text-night hover:bg-[#dcbd86]"
                : "border-line bg-raised text-ink hover:border-bark-deep hover:bg-[#35402a]"
            }`}
          >
            {o.label}
          </button>
        );
      })}
    </div>
  );
}

interface TickProps {
  label: string;
  on: boolean;
  onChange: (on: boolean) => void;
}

export function Tick({ label, on, onChange }: TickProps) {
  return (
    <label className="flex min-h-9 cursor-pointer items-center gap-2.5 rounded transition-colors hover:text-[#fff8e2]">
      <input
        type="checkbox"
        checked={on}
        onChange={(e) => onChange(e.currentTarget.checked)}
        className="size-[18px] cursor-pointer accent-[#c9a66b]"
      />
      {label}
    </label>
  );
}
