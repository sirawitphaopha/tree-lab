import type { Note } from "./synth";

const r = (a: number, b: number) => a + Math.random() * (b - a);
const many = (n: number, make: (i: number) => Note) => Array.from({ length: n }, (_, i) => make(i));

/** นกหวีดใส ไล่เสียงขึ้นลงเป็นวลี */
function whistle(): Note[] {
  const base = r(2300, 3400);
  const steps = [1, 1.26, 0.92, 1.5, 1.12];
  let at = 0;
  return many(3 + Math.floor(r(0, 4)), (i) => {
    const f = base * steps[(i * 2 + Math.floor(base)) % steps.length]!;
    const long = r(0.09, 0.24);
    const n: Note = { at, long, from: f * r(0.9, 1.1), to: f * r(0.86, 1.2), level: 0.1 };
    at += long + r(0.03, 0.1);
    return n;
  });
}

/** นกจิบ เสียงสั้นรัวแหลม */
function chatter(): Note[] {
  const f = r(3800, 5400);
  const gap = r(0.07, 0.12);
  return many(4 + Math.floor(r(0, 9)), (i) => ({ at: i * gap, long: 0.045, from: f * 1.25, to: f * 0.8, level: 0.07 }));
}

/** นกเสียงสั่นยาว */
function trill(): Note[] {
  const f = r(2600, 3600);
  return [{ at: 0, long: r(0.6, 1.3), from: f, to: f * r(0.9, 1.15), level: 0.065, shake: [r(22, 34), f * 0.09] }];
}

/** นกเขา ทุ้มเป็นจังหวะ */
function dove(): Note[] {
  const f = r(420, 520);
  return [
    { at: 0, long: 0.28, from: f, to: f * 1.12, level: 0.11 },
    { at: 0.38, long: 0.5, from: f * 1.1, to: f * 0.96, level: 0.13 },
    { at: 1.05, long: 0.4, from: f, to: f * 0.94, level: 0.1 },
  ];
}

export const BIRDSONG = [whistle, whistle, chatter, chatter, trill, dove];

/** นกคู่ร้องทักกันที่รัง เบาและสั้น */
export const nestCall = (): Note[] => many(3, (i) => ({ at: i * 0.13, long: 0.08, from: 3100, to: 3700, level: 0.05 }));

export const owl = (): Note[] => {
  const f = r(310, 370);
  return [
    { at: 0, long: 0.32, from: f, to: f * 0.95, level: 0.13 },
    { at: 0.62, long: 0.14, from: f, to: f, level: 0.1 },
    { at: 0.86, long: 0.62, from: f * 1.03, to: f * 0.88, level: 0.15, shake: [6, 5] },
  ];
};

export const frog = (): Note[] => {
  const f = r(170, 420);
  const gap = r(0.16, 0.3);
  return many(2 + Math.floor(r(0, 5)), (i) => ({
    at: i * gap,
    long: gap * 0.6,
    from: f,
    to: f * 1.2,
    level: 0.06,
    shake: [r(34, 58), f * 0.42],
    shape: "triangle",
  }));
};

/** กวางเห่าเตือน สั้นและแหบ */
export const deerBark = (): Note[] => [
  { at: 0, long: 0.22, from: 640, to: 390, level: 0.075, shake: [88, 170], shape: "sawtooth" },
];

/** กระรอกร้องถี่ ๆ */
export const squirrelChatter = (): Note[] => {
  const n = 5 + Math.floor(r(0, 8));
  return many(n, (i) => ({
    at: i * 0.105,
    long: 0.05,
    from: 2400,
    to: 1250,
    level: 0.05,
    shake: [120, 420],
    shape: "triangle",
  }));
};

/** จิ้งหรีดหนึ่งตัว ร้องเป็นชุดสามจังหวะ */
export const cricket = (pitch: number): Note[] =>
  many(3, (i) => ({ at: i * 0.062, long: 0.046, from: pitch, to: pitch * 0.995, level: 0.028 }));
