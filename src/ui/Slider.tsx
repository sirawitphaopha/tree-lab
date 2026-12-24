import { useId, type CSSProperties } from "react";

interface Props {
  /** ชื่อคงที่ ตัวตรวจหน้าเว็บใช้หาแถบ ไม่ผูกกับข้อความบนจอ */
  name: string;
  label: string;
  value: number;
  min: number;
  max: number;
  step: number;
  text: string;
  onChange: (v: number) => void;
}

export function Slider({ name, label, value, min, max, step, text, onChange }: Props) {
  const id = useId();
  const at = { "--at": `${((value - min) / (max - min)) * 100}%` } as CSSProperties;
  return (
    <div>
      <div className="flex items-baseline justify-between gap-3">
        <label htmlFor={id}>{label}</label>
        <output htmlFor={id} className="text-[13px] text-soft tabular-nums">
          {text}
        </output>
      </div>
      <input
        id={id}
        type="range"
        data-slider={name}
        className="slide"
        style={at}
        min={min}
        max={max}
        step={step}
        value={value}
        aria-valuetext={text}
        onChange={(e) => onChange(e.currentTarget.valueAsNumber)}
      />
    </div>
  );
}
