import * as THREE from "three";
import { ForestSound } from "../sound/forest";
import type { FloorData, FloorSettings, Params, WoodsData, ZooData } from "../engine/types";
import { newAir } from "./air";
import { Beams } from "./beams";
import { Bolt } from "./bolt";
import { Clocks } from "./clocks";
import { daylight, morning, type Daylight } from "./daylight";
import { Drift } from "./drift";
import { Ground } from "./ground";
import { Lights } from "./lights";
import { FIRST_LOOK, type Look } from "./look";
import { Rain } from "./rain";
import { weighSeasons } from "./seasons";
import { Sky } from "./sky";
import { Snowfall } from "./snowfall";
import { approach, CLIMATES, Lightning, type Climate } from "./weather";
import { Wildlife, type Nature } from "./wildlife";

const STUDIO = new THREE.Color("#8d9186");
/** แสงขยับน้อยกว่านี้ยังไม่ต้องคิดเงาใหม่ เรเดียน */
const SHADOW_TURN = 0.0025;
const SHADOW_MS = 330;
const MIRROR_MS = 900;
/** แถบหิมะทับถม 1 หนากี่เมตร */
const HEAP_M = 0.46;

const step = THREE.MathUtils.smoothstep;

/** โลกรอบต้นไม้ เวลา อากาศ แสง พื้นป่า และสิ่งมีชีวิต ไม่รวมอยู่ในไฟล์ .glb ที่บันทึก */
export class World {
  readonly group = new THREE.Group();
  readonly air = newAir();
  readonly sound = new ForestSound();
  readonly clocks = new Clocks();
  readonly ground: Ground;
  readonly wild: Wildlife;
  private lights = new Lights();
  private outdoors = new THREE.Group();
  private sky: Sky;
  private beams = new Beams(this.air.time);
  private drift = new Drift(this.air);
  private flakes = new Snowfall(this.air);
  private bolt = new Bolt();
  private lightning = new Lightning();
  private rain: Rain;
  private look: Look = FIRST_LOOK;
  private now: Climate = { ...CLIMATES.clear };
  private relief = 1;
  private cloudDrift = 0;
  private lastSeason = -1;
  private lastLight = new THREE.Vector3();
  private shadowAt = 0;
  private mirrorAt = 0;
  private mirrorStale = true;

  constructor(
    private scene: THREE.Scene,
    renderer: THREE.WebGLRenderer,
    sheet: THREE.Texture,
    private nature: Nature,
    zoo: ZooData,
  ) {
    this.ground = new Ground(sheet, this.air);
    this.wild = new Wildlife(sheet, this.air, nature, zoo);
    this.sky = new Sky(renderer, this.air);
    this.rain = new Rain(this.air, (x, z) => nature.height(x, z, 1));
    this.outdoors.add(this.sky.dome, this.beams.group, this.drift.group, this.bolt.mesh, this.rain.group, this.flakes.points, this.wild.group);
    this.group.add(this.lights.group, this.ground.group, this.outdoors);
  }

  get animals() {
    return this.wild.animals;
  }

  setFloor(d: FloorData, f: FloorSettings) {
    this.relief = f.relief;
    this.ground.setNear(d);
    this.rain.settle((x, z) => this.nature.height(x, z, f.relief));
    this.wild.setGround(f);
    this.shadowAt = 0;
    this.lastLight.set(0, 0, 0);
  }

  setWoods(d: WoodsData) {
    this.ground.setFar(d);
  }

  setTree(p: Params, nest: number[]) {
    this.wild.setTree(p, nest);
  }

  setLook(l: Look) {
    this.look = l;
    this.sound.set(l);
    this.clocks.follow(l.weather);
    const forest = l.place === "forest";
    this.outdoors.visible = forest;
    this.scene.background = forest ? null : STUDIO;
    this.scene.fog = forest ? this.lights.fog : null;
    this.mirrorStale = true;
  }

  /** หยุดลม เมฆ และฝุ่นไว้ที่วินาทีเดียวกัน ใช้ตอนเทียบภาพสองใบ */
  pin(seconds: number) {
    this.air.time.value = seconds;
    this.cloudDrift = 0;
  }

  /** กระโดดไปสภาพที่ตั้งไว้ทันที ใช้ตอนเปิดหน้าและตอนตรวจงาน */
  settle() {
    for (const k of Object.keys(this.now) as (keyof Climate)[]) this.now[k] = this.look[k];
    this.now.wet = Math.max(this.look.wet, Math.min(1, this.look.rain * 2.5));
    this.mirrorStale = true;
    this.mirrorAt = 0;
  }

  screen(camera: THREE.PerspectiveCamera, pixels: number) {
    this.wild.setScreen(pixels, camera.fov);
    this.flakes.setScreen(pixels, camera.fov);
  }

  /** ระดับที่กล้องห้ามต่ำกว่า */
  height(x: number, z: number) {
    return this.nature.height(x, z, this.relief) + this.air.deep.value;
  }

  /** ผิวที่สัตว์เดิน ดินบวกหิมะตรงจุดนั้น สูตรเดียวกับ terrain::drift */
  walkable(x: number, z: number) {
    const wave = Math.sin(x * 0.9) * Math.sin(z * 1.1) * 0.14 + Math.sin(x * 0.31 + z * 0.23) * 0.1;
    const well = 0.35 + 0.65 * step(Math.hypot(x, z), 0.9, 3);
    return this.nature.height(x, z, this.relief) + this.air.deep.value * (0.86 + wave) * well;
  }

  /** มีอะไรขยับอยู่ไหม พื้นเรียบไม่มีลมคือภาพนิ่ง */
  get restless() {
    return this.look.place === "forest" || this.look.gust > 0.01;
  }

  /** เดินโลกหนึ่งจังหวะ คืน true ถ้าต้องคิดเงาใหม่ */
  tick(dt: number, ms: number, camera: THREE.Camera): boolean {
    this.look = this.clocks.run(this.look, dt, ms, this.air.season.value.w);
    if (approach(this.now, this.look, dt)) this.mirrorStale = true;
    const [a, n, l] = [this.air, this.now, this.look];
    const forest = l.place === "forest";
    a.time.value += dt;
    a.gust.value = n.gust;
    a.wet.value = forest ? n.wet : 0;
    a.rain.value = forest ? n.rain : 0;
    a.deep.value = forest ? n.deep * HEAP_M : 0;
    // กิ่งกับใบขาวเต็มที่ตั้งแต่หิมะบนพื้นหนาราวฝ่ามือ
    a.snow.value = forest ? Math.min(1, n.deep * 2.2) : 0;
    weighSeasons(l.season, a.season.value);
    a.foliage.value.set(l.petals, l.bare);
    this.ground.show(l.ground, forest, a.deep.value);
    this.ground.shine(a.wet.value);
    this.cloudDrift += dt * 0.006 * (0.4 + n.gust);

    // ใบร่วงหรือขึ้นใหม่ เงาของพุ่มต้องเปลี่ยนตาม
    const turned = Math.abs(l.season - this.lastSeason) > 0.04;
    if (turned) this.lastSeason = l.season;
    if (forest) return this.outside(dt, ms, camera) || turned;
    return this.moved(this.lights.studio(l, a)) || turned;
  }

  private outside(dt: number, ms: number, camera: THREE.Camera): boolean {
    const [l, n, a] = [this.look, this.now, this.air];
    const d = daylight(l.hour, l.sunTurn);
    const flash = this.lightning.tick(dt, n.lightning);
    if (this.lightning.struck) this.sound.thunder(Math.min(1, 0.5 + n.lightning * 0.5));
    const s = this.lights.forest(d, l, n, a, flash, camera.position);
    const after = 0.22 * n.wet * (1 - Math.min(1, n.rain * 2));
    a.mist.value = l.mist * (0.95 * morning(l.hour) + after + 0.12 * d.night) * (1 - 0.18 * Math.min(3, n.gust));

    this.beams.aim(s.toLight, l.rays * s.beam * (1 + 0.9 * a.mist.value), this.lights.sun.color);
    this.sky.paint(d, { cloud: n.cloud, rainbow: n.rainbow, stars: l.stars, moon: l.moon, flash, fog: n.fog, gloom: s.gloom, snow: a.snow.value }, s.haze, this.cloudDrift);
    this.bolt.show(flash, camera);
    this.rain.set(n.rain, n.wet);
    this.flakes.set(n.snow);
    this.drift.set(l, n.rain, Math.min(1.5, s.sunlight + s.moonlight * 0.5), a.season.value);
    this.wild.step(dt, d.night, l, n, this.relief);
    this.listen(dt, d);
    this.mirror(ms);

    if (ms - this.shadowAt < SHADOW_MS || !this.moved(s.toLight)) return false;
    this.shadowAt = ms;
    this.mirrorStale = true;
    return true;
  }

  /** แสงหลักย้ายไปไกลพอจะต้องคิดเงาใหม่หรือยัง */
  private moved(toLight: THREE.Vector3): boolean {
    if (this.lastLight.distanceTo(toLight) <= SHADOW_TURN) return false;
    this.lastLight.copy(toLight);
    return true;
  }

  private listen(dt: number, d: Daylight) {
    const { birds, squirrels, deer, bees } = this.look;
    const dusk = Math.max(0, 1 - Math.abs(d.height - 6) / 14);
    this.sound.tick(dt, { ...this.now, night: d.night, dusk, winter: this.air.season.value.w, birds, squirrels, deer, bugs: bees });
  }

  /** ภาพสะท้อนฟ้าทำใหม่เป็นระยะ ไม่ใช่ทุกเฟรม */
  private mirror(ms: number) {
    if (!this.mirrorStale || (this.mirrorAt > 0 && ms - this.mirrorAt < MIRROR_MS)) return;
    this.mirrorAt = ms;
    this.mirrorStale = false;
    this.ground.reflect(this.sky.reflection());
  }

  /** สว่างขึ้นตอนกลางคืน ให้ยังเห็นป่าใต้แสงจันทร์ หรี่ลงเมื่อหิมะขาวทั้งป่า ไม่งั้นลายหิมะหาย */
  get exposure() {
    if (this.look.place !== "forest") return 0.9;
    const { night } = daylight(this.look.hour, 0);
    return (1.05 + 0.5 * night) * (1 - 0.3 * this.air.snow.value * (1 - night));
  }

  dispose() {
    this.sound.stop();
    this.wild.dispose();
    this.sky.dispose();
  }
}
