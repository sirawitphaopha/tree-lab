import type { Volumes } from "../sound/forest";
import { CLIMATES, type Climate, type Weather } from "./weather";

export type Place = "forest" | "studio";

/** ทุกอย่างที่ปรับแล้วเห็นผลทันทีโดยไม่ต้องปั้นใหม่ */
export interface Look extends Climate, Volumes {
  place: Place;
  ground: boolean;
  spin: boolean;
  /** ความคมของภาพ ลดแล้วการ์ดจอทำงานน้อยลง */
  sharp: number;
  /** แสดงตัวเลข FPS ที่มุมจอ */
  fps: boolean;
  /** เวลาในวัน 0 ถึง 24 */
  hour: number;
  /** ฤดู 0 ใบไม้ผลิ 1 ร้อน 2 ใบไม้ร่วง 3 หนาว ไล่ต่อเนื่องถึง 4 */
  season: number;
  seasonRuns: boolean;
  /** ผ่านไปกี่ฤดูต่อหนึ่งนาทีจริง */
  seasonPace: number;
  /** ดอกตอนใบไม้ผลิ กับใบที่ร่วงตอนหนาว */
  petals: number;
  bare: number;
  clockRuns: boolean;
  /** เวลาในป่าเดินกี่ชั่วโมงต่อหนึ่งนาทีจริง */
  clock: number;
  weather: Weather;
  weatherRuns: boolean;
  sunTurn: number;
  sun: number;
  moon: number;
  stars: number;
  shade: number;
  rays: number;
  mist: number;
  butterflies: number;
  bees: number;
  dragonflies: number;
  fireflies: number;
  birds: number;
  rabbits: number;
  hedgehogs: number;
  deer: number;
  squirrels: number;
  dust: number;
  chips: number;
  falling: number;
}

export const FIRST_LOOK: Look = {
  place: "forest",
  ground: true,
  spin: false,
  sharp: 0.9,
  fps: true,
  hour: 9.5,
  season: 1,
  seasonRuns: false,
  seasonPace: 2,
  petals: 1,
  bare: 1,
  clockRuns: false,
  clock: 6,
  weather: "clear",
  weatherRuns: false,
  sunTurn: 70,
  sun: 1,
  moon: 1,
  stars: 1,
  shade: 1,
  rays: 1,
  mist: 1,
  butterflies: 1,
  bees: 1,
  dragonflies: 1,
  fireflies: 1,
  birds: 1,
  rabbits: 1,
  hedgehogs: 1,
  deer: 1,
  squirrels: 1,
  dust: 1,
  chips: 1,
  falling: 1,
  sound: true,
  volume: 0.7,
  windVolume: 1,
  rainVolume: 1,
  birdVolume: 1,
  bugVolume: 1,
  beastVolume: 1,
  ...CLIMATES.clear,
};
