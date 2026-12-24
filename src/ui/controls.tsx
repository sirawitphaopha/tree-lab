import type { Animal, FloorKey, TreeKey } from "../engine/types";
import { clockText } from "../scene/daylight";
import type { Look } from "../scene/look";
import { seasonText } from "../scene/seasons";
import type { Weather } from "../scene/weather";
import type { ViewName } from "../scene/views";

export type LookKey = { [K in keyof Look]: Look[K] extends number ? K : never }[keyof Look];

export interface Range<K extends string> {
  key: K;
  label: string;
  min: number;
  max: number;
  step: number;
  /** วิธีเขียนค่าให้อ่านง่าย */
  show: (v: number) => string;
}

const percent = (v: number) => `${Math.round(v * 100)}%`;
const degree = (v: number) => `${Math.round(v)}°`;

/** แถบที่ค่าตั้งต้นคือ 100% และเร่งได้ถึง max เท่า */
const much = <K extends string>(key: K, label: string, max = 2): Range<K> => ({
  key,
  label,
  min: 0,
  max,
  step: 0.05,
  show: percent,
});
/** แถบที่เต็มที่คือ 100% */
const part = <K extends string>(key: K, label: string): Range<K> => ({
  key,
  label,
  min: 0,
  max: 1,
  step: 0.02,
  show: percent,
});

export const SHAPE: Range<TreeKey>[] = [
  { key: "thickness", label: "ความหนากิ่ง", min: 0.6, max: 1.6, step: 0.05, show: percent },
  much("crook", "ความคดของกิ่ง"),
  much("lumps", "ปุ่มปมบนผิว", 2.5),
  much("twigs", "กิ่งเล็ก"),
  { key: "detail", label: "ความละเอียดโพลีกอน", min: 0.6, max: 2, step: 0.1, show: percent },
];

export const BARK: Range<TreeKey>[] = [
  much("bark_depth", "ความลึกร่องเปลือก", 2.5),
  { key: "bark_scale", label: "ขนาดสะเก็ด", min: 0.5, max: 2, step: 0.05, show: percent },
  part("lichen", "ไลเคนสีครีม"),
  part("moss", "สีเขียวของมอส"),
  part("warmth", "โทนน้ำตาลส้ม"),
];

export const LEAVES: Range<TreeKey>[] = [
  much("leaves", "ปริมาณใบ"),
  much("vines", "เถาห้อย"),
  { key: "leaf_size", label: "ขนาดช่อใบ", min: 0.6, max: 1.6, step: 0.05, show: percent },
  part("leaf_tone", "ใบอมทอง"),
];

export const GROWTH: Range<TreeKey>[] = [
  much("tufts", "มอสฟู"),
  much("ferns", "เฟิร์น"),
  much("epiphytes", "พืชต้นเล็ก"),
  much("orchids", "กล้วยไม้"),
  much("beard", "ฝอยลม"),
  much("brackets", "เห็ดหิ้ง"),
  { key: "eggs", label: "ไข่ในรังนก", min: -1, max: 6, step: 1, show: (v) => (v < 0 ? "ไม่มีรัง" : `${v} ฟอง`) },
];

export const FLOOR: Range<FloorKey>[] = [
  much("relief", "ความสูงของเนิน"),
  much("cover", "ไม้คลุมดิน"),
  much("grass", "หญ้า"),
  much("weeds", "วัชพืช"),
  much("flowers", "ดอกไม้ป่า"),
  much("ferns", "เฟิร์นตามพื้น"),
  much("saplings", "กล้าไม้และต้นเล็ก"),
  much("litter", "ใบไม้แห้ง"),
  much("stones", "หิน"),
  much("mushrooms", "เห็ด"),
  much("logs", "ขอนไม้และกิ่งแห้ง"),
  much("forest", "ป่ารอบลาน"),
  part("variety", "ชนิดไม้ปนกันในป่า"),
];

export const TIME: Range<LookKey>[] = [
  { key: "hour", label: "เวลา", min: 0, max: 24, step: 0.05, show: clockText },
  { key: "clock", label: "เวลาเดินเร็ว", min: 0.5, max: 40, step: 0.5, show: (v) => `${v} ชม./นาที` },
  { key: "sunTurn", label: "ทิศดวงอาทิตย์", min: -180, max: 180, step: 1, show: degree },
  much("sun", "ความแรงแดด"),
  much("moon", "แสงจันทร์", 3),
  much("stars", "ดาว"),
  much("shade", "ความสว่างในเงา", 2.5),
  much("rays", "ลำแสงลอดใบ", 3),
];

export const SEASON: Range<LookKey>[] = [
  { key: "season", label: "ฤดู", min: 0, max: 4, step: 0.02, show: seasonText },
  { key: "seasonPace", label: "ฤดูเปลี่ยนเร็ว", min: 0.5, max: 8, step: 0.5, show: (v) => `${v} ฤดู/นาที` },
  much("petals", "ดอกตอนใบไม้ผลิ"),
  part("bare", "ใบร่วงตอนหนาว"),
];

export const SEASONS: { value: number; label: string }[] = [
  { value: 0, label: "ใบไม้ผลิ" },
  { value: 1, label: "ร้อน" },
  { value: 2, label: "ใบไม้ร่วง" },
  { value: 3, label: "หนาว" },
];

export const AIR: Range<LookKey>[] = [
  part("cloud", "เมฆ"),
  part("rain", "ฝน"),
  much("gust", "แรงลม", 4),
  part("fog", "หมอกทั้งป่า"),
  much("mist", "หมอกยามเช้า"),
  part("wet", "ความเปียก"),
  part("snow", "หิมะตก"),
  much("deep", "หิมะทับถม"),
  part("lightning", "ฟ้าแลบ"),
  part("rainbow", "รุ้งกินน้ำ"),
];

export const LIVING: Range<LookKey>[] = [
  much("butterflies", "ผีเสื้อ"),
  much("bees", "ผึ้งและแมลงหวี่"),
  much("dragonflies", "แมลงปอ"),
  much("fireflies", "หิ่งห้อย"),
  much("birds", "นก"),
  much("squirrels", "กระรอก"),
  much("rabbits", "กระต่าย"),
  much("hedgehogs", "เม่นแคระ"),
  much("deer", "กวาง"),
  much("dust", "ละอองฝุ่น"),
  much("chips", "เศษใบเศษเปลือก"),
  much("falling", "ใบไม้ร่วง"),
];

export const VIEW: Range<LookKey>[] = [
  { key: "sharp", label: "ความคมของภาพ", min: 0.4, max: 1, step: 0.05, show: percent },
];

export const SOUND: Range<LookKey>[] = [
  part("volume", "ความดังทั้งหมด"),
  much("windVolume", "ลมและใบไม้"),
  much("rainVolume", "ฝนและฟ้าร้อง"),
  much("birdVolume", "นก"),
  much("bugVolume", "แมลงและกบ"),
  much("beastVolume", "กวางและกระรอก"),
];

export const HOURS: { value: number; label: string }[] = [
  { value: 6.3, label: "รุ่งเช้า" },
  { value: 9.5, label: "สาย" },
  { value: 12, label: "เที่ยง" },
  { value: 17.3, label: "เย็น" },
  { value: 22, label: "กลางคืน" },
];

export const WEATHERS: { value: Weather; label: string }[] = [
  { value: "clear", label: "แดดออก" },
  { value: "cloudy", label: "เมฆมาก" },
  { value: "rain", label: "ฝนตก" },
  { value: "storm", label: "พายุ" },
  { value: "after", label: "หลังฝน" },
  { value: "fog", label: "หมอกลง" },
  { value: "snow", label: "หิมะตก" },
];

export const VIEWS: { value: ViewName; label: string }[] = [
  { value: "photo", label: "มุมเดียวกับภาพ" },
  { value: "right", label: "ด้านขวา" },
  { value: "back", label: "ด้านหลัง" },
  { value: "left", label: "ด้านซ้าย" },
  { value: "bark", label: "ใกล้เปลือก" },
  { value: "under", label: "มองขึ้นยอด" },
  { value: "nest", label: "รังนก" },
  { value: "floor", label: "พื้นป่า" },
  { value: "sky", label: "ท้องฟ้า" },
];

/** ปุ่มให้กล้องตามสัตว์ กดซ้ำเปลี่ยนตัว */
export const FOLLOWS: { value: Animal; label: string }[] = [
  { value: "deer", label: "ตามกวาง" },
  { value: "rabbit", label: "ตามกระต่าย" },
  { value: "squirrel", label: "ตามกระรอก" },
  { value: "bird", label: "ตามนก" },
  { value: "hedgehog", label: "ตามเม่น" },
];

/** ค่าที่เปลี่ยนแล้วต้องสร้างลายเปลือกใหม่ ค่าอื่นทั้งหมดต้องปั้นต้นใหม่ */
export const BARK_ONLY: ReadonlySet<TreeKey> = new Set(["bark_depth", "lichen"]);
/** ค่าพื้นป่าที่กระทบป่ารอบลานด้วย */
export const WOODS_TOO: ReadonlySet<FloorKey> = new Set(["seed", "relief", "forest", "variety"]);
/** ค่าพื้นป่าที่ไม่กระทบพื้นใกล้ต้น */
export const WOODS_ONLY: ReadonlySet<FloorKey> = new Set(["forest", "variety"]);
