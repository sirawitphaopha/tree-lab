import { FIRST_LOOK, type Look } from "../scene/look";
import type { TreeScene } from "../scene/TreeScene";
import type { ViewName } from "../scene/views";
import { CLIMATES, type Weather } from "../scene/weather";

/** ตั้งฉากเป็นสภาพหนึ่งทันที ใช้ตอนดูภาพและตรวจงาน ไม่แตะค่าที่ผู้ใช้ตั้งไว้ */
export function show(s: TreeScene, hour: number, weather: Weather, view: ViewName, more: Partial<Look> = {}) {
  s.setLook({ ...FIRST_LOOK, hour, weather, ...CLIMATES[weather], ...more });
  s.world.settle();
  s.jump(view);
}
