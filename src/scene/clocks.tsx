import type { Look } from "./look";
import { CLIMATES, CYCLE, HEAP, type Climate, type Weather } from "./weather";

export type Auto = Pick<Look, "hour" | "weather" | "season"> & Partial<Climate>;

/** นาฬิกาของป่า เวลา ฤดู อากาศที่เปลี่ยนเอง และหิมะที่กองสูงขึ้นระหว่างตก */
export class Clocks {
  /** บอกหน้าจอให้แถบขยับตาม */
  onAuto: (a: Auto) => void = () => {};
  private at = 0;
  private left = CYCLE[0]![1];
  private toldAt = 0;

  /** ผู้ใช้เลือกอากาศเอง นับรอบต่อจากอากาศนั้น */
  follow(weather: Weather) {
    if (weather === CYCLE[this.at]![0]) return;
    // หิมะไม่อยู่ในรอบปกติ นับว่าอยู่ช่วงฝน
    const as = weather === "snow" ? "rain" : weather;
    this.at = Math.max(
      0,
      CYCLE.findIndex(([w]) => w === as),
    );
    this.left = CYCLE[this.at]![1];
  }

  /** เดินไปหนึ่งจังหวะ คืนค่าชุดใหม่ ไม่มีอะไรเดินเองคืนชุดเดิม winter คือน้ำหนักฤดูหนาว */
  run(l: Look, dt: number, ms: number, winter: number): Look {
    const heaping = l.snow > 0.02 && l.deep < HEAP.most && l.place === "forest";
    if (!l.clockRuns && !l.weatherRuns && !l.seasonRuns && !heaping) return l;
    const next: Auto = { hour: l.hour, weather: l.weather, season: l.season };
    if (heaping) next.deep = Math.min(HEAP.most, l.deep + dt * l.snow * HEAP.pace);
    if (l.seasonRuns) next.season = (l.season + (dt * l.seasonPace) / 60) % 4;
    if (l.clockRuns) next.hour = (l.hour + (dt * l.clock) / 60) % 24;
    if (l.weatherRuns) this.turn(next, dt, winter);
    if (next.weather !== l.weather || ms - this.toldAt > 200) {
      this.toldAt = ms;
      this.onAuto(next);
    }
    return { ...l, ...next };
  }

  private turn(next: Auto, dt: number, winter: number) {
    this.left -= dt;
    if (this.left > 0) return;
    this.at = (this.at + 1) % CYCLE.length;
    [next.weather, this.left] = CYCLE[this.at]!;
    // หน้าหนาวฝนกลายเป็นหิมะ
    if (winter > 0.5 && (next.weather === "rain" || next.weather === "storm")) next.weather = "snow";
    Object.assign(next, CLIMATES[next.weather]);
  }
}
