import * as THREE from "three";
import type { Air } from "./air";
import { daylight, type Daylight } from "./daylight";
import type { Look } from "./look";
import type { Climate } from "./weather";

const MOONLIGHT = new THREE.Color("#a9c2ff");
const WHITE = new THREE.Color("#ffffff");
const step = THREE.MathUtils.smoothstep;

/** สีเทาที่สว่างเท่าสีเดิม อมฟ้านิดหนึ่ง */
export function grayOf(c: THREE.Color) {
  const v = c.r * 0.3 + c.g * 0.5 + c.b * 0.2;
  return new THREE.Color(v * 0.94, v, v * 1.05);
}

/** แสงของชั่วโมงนี้ ส่วนอื่นของโลกใช้ต่อ */
export interface Shine {
  /** ทิศของแสงหลัก ดวงอาทิตย์หรือดวงจันทร์ */
  toLight: THREE.Vector3;
  haze: THREE.Color;
  gloom: number;
  /** ความแรงแดดกับจันทร์หลังหักเมฆหมอก */
  sunlight: number;
  moonlight: number;
  beam: number;
}

/** ไฟทั้งหมดของฉาก แดดกับแสงจันทร์ใช้ดวงเดียวกันสลับทิศ เงาจึงคิดครั้งเดียว */
export class Lights {
  readonly group = new THREE.Group();
  readonly sun = new THREE.DirectionalLight("#ffe9c2", 1);
  readonly fog = new THREE.FogExp2("#4f6340", 0.0085);
  private dome = new THREE.HemisphereLight("#c6d69a", "#4a4326", 1);
  /** แสงสะท้อนจากใบรอบข้าง ไม่มีเงา ช่วยให้เห็นรายละเอียดเปลือกในร่ม */
  private bounce = new THREE.DirectionalLight("#dfe6a8", 1);

  constructor() {
    this.sun.castShadow = true;
    const s = this.sun.shadow;
    s.mapSize.set(4096, 4096);
    s.camera.left = s.camera.bottom = -18;
    s.camera.right = s.camera.top = 18;
    s.camera.near = 5;
    s.camera.far = 90;
    s.bias = -0.0004;
    s.normalBias = 0.035;
    this.sun.target.position.set(0, 6.5, 0);
    this.group.add(this.sun, this.sun.target, this.dome, this.bounce);
  }

  private aim(toLight: THREE.Vector3) {
    this.sun.position.copy(toLight).multiplyScalar(45).add(this.sun.target.position);
  }

  forest(d: Daylight, l: Look, n: Climate, a: Air, flash: number, eye: THREE.Vector3): Shine {
    const gray = step(n.cloud, 0.35, 0.95);
    const dim = (1 - gray * 0.86) * (1 - 0.6 * n.fog);
    const byDay = d.height > -3;
    const sunlight = l.sun * d.sunPower * dim;
    const moonlight = l.moon * d.moonPower * (1 - gray * 0.75) * (1 - 0.4 * n.fog);
    const toLight = byDay ? d.toSun : d.toMoon;
    this.sun.color.copy(byDay ? d.sun : MOONLIGHT);
    this.sun.intensity = byDay ? 11 * sunlight : 3.8 * moonlight;
    this.aim(toLight);

    // ฝนหนักฟ้ามืดลงทั้งป่า
    const gloom = 1 - 0.42 * step(n.rain, 0.25, 1) - 0.1 * gray;
    const fill = d.fill * l.shade * gloom;
    const pale = grayOf(d.skyLight);
    // หิมะสะท้อนแสงขึ้นมาทั้งป่า และแสงฟ้าไม่ย้อมเขียวจากใบไม้
    const white = a.snow.value;
    this.dome.color
      .copy(d.skyLight)
      .lerp(pale, gray * 0.6)
      .lerp(pale.clone().multiplyScalar(1.12), white * 0.85);
    this.dome.groundColor.copy(d.groundLight).lerp(pale, white * 0.55);
    this.dome.intensity = fill + flash * 7;
    this.bounce.color.copy(d.skyLight).lerp(WHITE, 0.25);
    this.bounce.intensity = 0.72 * fill * (1 - 0.5 * d.night) + flash * 2;
    this.bounce.position.copy(eye).setY(6);

    a.toSun.value.copy(toLight);
    a.glow.value.copy(this.sun.color).multiplyScalar(byDay ? sunlight * 0.62 : moonlight * 0.1);
    a.ambient.value.copy(this.dome.color).multiplyScalar(0.17 * fill + flash * 0.8 + 0.02);
    const haze = d.haze.clone().lerp(grayOf(d.horizon).multiplyScalar(0.62), Math.max(gray * 0.6, n.fog * 0.8));
    haze.multiplyScalar(gloom).lerp(WHITE, flash * 0.12);
    this.fog.color.copy(haze);
    this.fog.density = 0.0078 + 0.046 * Math.pow(n.fog, 1.4) + 0.004 * n.rain;
    return {
      toLight,
      haze,
      gloom,
      sunlight,
      moonlight,
      beam: byDay ? d.sunPower * dim * dim * l.sun : 0.42 * moonlight,
    };
  }

  /** ไฟคงที่ของฉากพื้นเรียบ คืนทิศของแสงหลัก */
  studio(l: Look, a: Air): THREE.Vector3 {
    const { toSun } = daylight(9.5, l.sunTurn);
    this.sun.color.set("#fff8ec");
    this.sun.intensity = 6 * l.sun;
    this.aim(toSun);
    this.dome.color.set("#ffffff");
    this.dome.groundColor.set("#8b8478");
    this.dome.intensity = 1.6 * l.shade;
    this.bounce.intensity = 0.5 * l.shade;
    a.toSun.value.copy(toSun);
    return toSun;
  }
}
