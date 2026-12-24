import * as THREE from "three";

/** แสงและสีฟ้าของชั่วโมงหนึ่ง คิดจากความสูงของดวงอาทิตย์ */
export interface Daylight {
  toSun: THREE.Vector3;
  toMoon: THREE.Vector3;
  /** ความสูงดวงอาทิตย์ องศา ติดลบคือใต้ขอบฟ้า */
  height: number;
  /** 0 กลางวัน 1 กลางคืน */
  night: number;
  sunPower: number;
  moonPower: number;
  sun: THREE.Color;
  zenith: THREE.Color;
  horizon: THREE.Color;
  skyLight: THREE.Color;
  groundLight: THREE.Color;
  haze: THREE.Color;
  fill: number;
}

interface Stop {
  at: number;
  sun: THREE.Color;
  zenith: THREE.Color;
  horizon: THREE.Color;
  sky: THREE.Color;
  ground: THREE.Color;
  haze: THREE.Color;
  fill: number;
}

const stop = (at: number, fill: number, ...c: [string, string, string, string, string, string]): Stop => {
  const [sun, zenith, horizon, sky, ground, haze] = c.map((x) => new THREE.Color(x)) as [
    THREE.Color,
    THREE.Color,
    THREE.Color,
    THREE.Color,
    THREE.Color,
    THREE.Color,
  ];
  return { at, fill, sun, zenith, horizon, sky, ground, haze };
};

//                    แดด        กลางฟ้า     ขอบฟ้า     แสงจากฟ้า    แสงจากดิน   หมอกไกล
const STOPS: Stop[] = [
  stop(-14, 1.7, "#ff6a30", "#071026", "#16284a", "#4a6db4", "#1a2740", "#101d33"),
  stop(-5, 1.5, "#ff5a28", "#142247", "#7a4552", "#5c5f8c", "#2a2636", "#2a2a3a"),
  stop(1.5, 1.15, "#ff9d5e", "#38598f", "#f09a58", "#b79a8c", "#4b3b2c", "#8a6a50"),
  stop(9, 1.5, "#ffc184", "#3f74b8", "#f3cf9c", "#c8bd92", "#57492c", "#7f7d5c"),
  stop(26, 1.9, "#ffe0aa", "#2f6cbd", "#bcd6e6", "#c3d48c", "#5a4f2c", "#5f7655"),
];

const DEG = Math.PI / 180;
const step = (a: number, b: number, x: number) => THREE.MathUtils.smoothstep(x, a, b);

function direction(height: number, turn: number) {
  return new THREE.Vector3(Math.sin(turn) * Math.cos(height), Math.sin(height), Math.cos(turn) * Math.cos(height));
}

/** turn คือทิศของดวงอาทิตย์ตอนเที่ยง องศา 0 คือจากหลังกล้องแรก */
export function daylight(hour: number, turn: number): Daylight {
  const height = 68 * Math.sin(((hour - 6) / 12) * Math.PI);
  const toSun = direction(height * DEG, (turn + (hour - 12) * 12.75) * DEG);
  // ดวงจันทร์ขึ้นตอนหัวค่ำ ลอยต่ำพอให้เห็นจากกล้องแรก
  const late = ((hour + 12) % 24) - 12;
  const toMoon = direction(22 * Math.sin(((hour - 18) / 12) * Math.PI) * DEG, (turn + 91 + late * 9) * DEG);

  let i = 0;
  while (i < STOPS.length - 2 && height > STOPS[i + 1]!.at) i++;
  const [a, b] = [STOPS[i]!, STOPS[i + 1]!];
  const t = THREE.MathUtils.clamp((height - a.at) / (b.at - a.at), 0, 1);
  const mix = (k: "sun" | "zenith" | "horizon" | "sky" | "ground" | "haze") => a[k].clone().lerp(b[k], t);
  return {
    toSun,
    toMoon,
    height,
    night: 1 - step(-9, 5, height),
    sunPower: step(-1.5, 11, height),
    moonPower: (1 - step(-11, -4, height)) * step(-0.02, 0.12, toMoon.y),
    sun: mix("sun"),
    zenith: mix("zenith"),
    horizon: mix("horizon"),
    skyLight: mix("sky"),
    groundLight: mix("ground"),
    haze: mix("haze"),
    fill: a.fill + (b.fill - a.fill) * t,
  };
}

/** หมอกยามเช้า ก่อตัวก่อนฟ้าสาง หนาสุดตอนรุ่งเช้า จางเมื่อแดดแรง */
export function morning(hour: number) {
  return step(3.2, 5.4, hour) * (1 - step(7.4, 9.6, hour));
}

export function clockText(hour: number) {
  const m = Math.round(hour * 60) % 1440;
  return `${String(Math.floor(m / 60)).padStart(2, "0")}:${String(m % 60).padStart(2, "0")}`;
}
