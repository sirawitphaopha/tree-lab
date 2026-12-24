import { Bed, noiseBuffer, sing, type Note } from "./synth";
import { BIRDSONG, cricket, deerBark, frog, nestCall, owl, squirrelChatter } from "./voices";

/** สภาพป่าที่เสียงต้องรู้ */
export interface Scene {
  night: number;
  /** รุ่งเช้ากับเย็นนกร้องถี่ */
  dusk: number;
  rain: number;
  snow: number;
  gust: number;
  wet: number;
  /** น้ำหนักฤดูหนาว */
  winter: number;
  birds: number;
  squirrels: number;
  deer: number;
  bugs: number;
}

export interface Volumes {
  sound: boolean;
  volume: number;
  windVolume: number;
  rainVolume: number;
  birdVolume: number;
  bugVolume: number;
  beastVolume: number;
}

type Waits = "bird" | "owl" | "frog" | "deer" | "squirrel" | "nest";

/** จิ้งหรีดแต่ละตัวมีเสียงสูงต่ำ จังหวะ และที่อยู่ของมัน */
const CHOIR = Array.from({ length: 9 }, (_, i) => ({
  pitch: 3900 + i * 173,
  pace: 0.42 + ((i * 0.618) % 1) * 0.4,
  pan: ((i * 0.37) % 1) * 1.8 - 0.9,
  next: i * 0.13,
}));

/** วงเสียงของป่า สังเคราะห์สดทั้งหมด เริ่มหลังผู้ใช้แตะหน้าเว็บครั้งแรกตามกติกาของเบราว์เซอร์ */
export class ForestSound {
  private ctx: AudioContext | null = null;
  private master!: GainNode;
  private lanes!: Record<"wind" | "rain" | "birds" | "bugs" | "beasts", GainNode>;
  private beds!: Record<"wind" | "leaves" | "rain" | "drops" | "cicada", Bed>;
  private rumble!: AudioBuffer;
  private v: Volumes | null = null;
  private wait: Record<Waits, number> = { bird: 1, owl: 6, frog: 3, deer: 20, squirrel: 8, nest: 9 };
  private wave = 0;

  /** เรียกจากการแตะหน้าเว็บเท่านั้น เบราว์เซอร์ถึงยอมให้มีเสียง */
  wake() {
    if (!this.v?.sound) return;
    if (!this.ctx) this.build();
    void this.ctx?.resume();
  }

  get playing() {
    return this.ctx?.state === "running" && !!this.v?.sound;
  }

  set(v: Volumes) {
    this.v = v;
    const c = this.ctx;
    if (!c) return;
    const now = c.currentTime;
    this.master.gain.setTargetAtTime(v.sound ? v.volume * 0.9 : 0, now, 0.15);
    for (const [lane, level] of [
      ["wind", v.windVolume],
      ["rain", v.rainVolume],
      ["birds", v.birdVolume],
      ["bugs", v.bugVolume],
      ["beasts", v.beastVolume],
    ] as const)
      this.lanes[lane].gain.setTargetAtTime(level, now, 0.15);
    if (v.sound) void c.resume();
  }

  private build() {
    const c = (this.ctx = new AudioContext());
    this.master = c.createGain();
    this.master.gain.value = 0;
    // กันเสียงรวมแตกตอนพายุกับฟ้าร้องซ้อนกัน
    const guard = c.createDynamicsCompressor();
    this.master.connect(guard).connect(c.destination);
    const lane = () => {
      const g = c.createGain();
      g.connect(this.master);
      return g;
    };
    this.lanes = { wind: lane(), rain: lane(), birds: lane(), bugs: lane(), beasts: lane() };
    const [white, brown] = [noiseBuffer(c, false), noiseBuffer(c, true)];
    this.rumble = brown;
    this.beds = {
      wind: new Bed(c, this.lanes.wind, brown, "lowpass", 380, 0.4),
      leaves: new Bed(c, this.lanes.wind, white, "bandpass", 3600, 0.5),
      rain: new Bed(c, this.lanes.rain, white, "highpass", 1400, 0.3),
      drops: new Bed(c, this.lanes.rain, white, "bandpass", 620, 0.8),
      cicada: new Bed(c, this.lanes.bugs, white, "bandpass", 5200, 14),
    };
    if (this.v) this.set(this.v);
  }

  private play(lane: AudioNode, notes: Note[], far = Math.random()) {
    if (this.ctx)
      sing(
        this.ctx,
        lane,
        notes.map((n) => ({ ...n, level: n.level * (1 - 0.65 * far) })),
        Math.random() * 1.7 - 0.85,
        far,
      );
  }

  /** ฟ้าร้องตามหลังฟ้าแลบตามระยะทาง */
  thunder(power: number) {
    const c = this.ctx;
    if (!c || !this.playing) return;
    const at = c.currentTime + 0.5 + Math.random() * 1.8;
    const long = 3.2 + Math.random() * 3;
    const [s, f, g] = [c.createBufferSource(), c.createBiquadFilter(), c.createGain()];
    s.buffer = this.rumble;
    s.loop = true;
    f.type = "lowpass";
    f.frequency.setValueAtTime(900, at);
    f.frequency.exponentialRampToValueAtTime(70, at + long);
    g.gain.setValueAtTime(0, at);
    g.gain.linearRampToValueAtTime(1.5 * power, at + 0.05);
    // เสียงครืนเป็นลูก ๆ
    for (let t = 0.35; t < long - 0.4; t += 0.25 + Math.random() * 0.5)
      g.gain.linearRampToValueAtTime(1.2 * power * (1 - t / long) * (0.35 + Math.random() * 0.8), at + t);
    g.gain.linearRampToValueAtTime(0, at + long);
    s.connect(f).connect(g).connect(this.lanes.rain);
    s.start(at);
    s.stop(at + long + 0.1);
  }

  /** นกคู่ผลัดเวรที่รัง */
  nest() {
    if (this.playing) this.play(this.lanes.birds, nestCall(), 0.1);
  }

  tick(dt: number, s: Scene) {
    const c = this.ctx;
    if (!c || !this.playing) return;
    const now = c.currentTime;
    this.wave += dt;
    // ลมมาเป็นระลอก
    const swell = 0.62 + 0.25 * Math.sin(this.wave * 0.31) + 0.18 * Math.sin(this.wave * 0.83 + 2);
    const wind = Math.min(2.6, s.gust) * swell;
    this.beds.wind.to(0.1 * wind + 0.05 * Math.max(0, s.gust - 1.5), now, 240 + 190 * wind);
    this.beds.leaves.to(0.018 * wind * (1 - 0.75 * s.winter), now, 2700 + 700 * wind);
    this.beds.rain.to(0.13 * s.rain + 0.004 * s.snow, now, 1900 - 800 * s.rain);
    this.beds.drops.to(0.12 * s.rain * s.rain + 0.02 * s.wet * (1 - s.rain), now);
    const quiet = 1 - Math.min(1, s.rain * 1.6);
    const hot = Math.max(0, 1 - s.night * 2) * (1 - s.dusk) * (1 - s.winter);
    this.beds.cicada.to(
      0.055 *
        hot *
        quiet *
        s.bugs *
        (0.55 + 0.45 * Math.sin(this.wave * 0.23)) *
        (0.8 + 0.2 * Math.sin(this.wave * 37)),
      now,
    );

    this.due("bird", dt, s.birds * (1 - s.night) * quiet * (1 - 0.75 * s.winter) * (1 + 1.6 * s.dusk), [0.8, 3.4], () =>
      this.play(this.lanes.birds, BIRDSONG[Math.floor(Math.random() * BIRDSONG.length)]!()),
    );
    this.due("owl", dt, s.birds * s.night * quiet, [9, 24], () =>
      this.play(this.lanes.birds, owl(), 0.35 + Math.random() * 0.5),
    );
    this.due("frog", dt, (s.night * 0.8 + s.wet * 0.7) * (1 - s.winter) * (1 - 0.6 * s.rain) * s.bugs, [0.7, 3.2], () =>
      this.play(this.lanes.bugs, frog()),
    );
    this.due("deer", dt, s.deer, [28, 70], () => this.play(this.lanes.beasts, deerBark(), 0.3 + Math.random() * 0.6));
    this.due("squirrel", dt, s.squirrels * (1 - s.night) * quiet, [9, 26], () =>
      this.play(this.lanes.beasts, squirrelChatter(), Math.random() * 0.6),
    );

    const choir = s.night * quiet * s.bugs * (1 - s.winter);
    CHOIR.forEach((k, i) => {
      k.next -= dt;
      if (k.next > 0) return;
      k.next = k.pace * (0.9 + Math.random() * 0.2);
      if (choir * CHOIR.length > i + 0.3)
        sing(
          c,
          this.lanes.bugs,
          cricket(k.pitch).map((n) => ({ ...n, level: n.level * (0.4 + 0.6 * ((i * 0.77) % 1)) })),
          k.pan,
          0.1,
        );
    });
  }

  /** much คือความถี่เทียบกับปกติ ศูนย์คือไม่มีเสียงนี้ */
  private due(k: Waits, dt: number, much: number, [a, b]: [number, number], play: () => void) {
    this.wait[k] -= dt * Math.min(3, much);
    if (this.wait[k] > 0) return;
    this.wait[k] = a + Math.random() * (b - a);
    play();
  }

  stop() {
    void this.ctx?.close();
    this.ctx = null;
  }
}
