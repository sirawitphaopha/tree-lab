/** เครื่องมือสร้างเสียงจากศูนย์ ไม่มีไฟล์เสียง */

/** เสียงซ่ายาวสี่วินาทีวนได้ไม่สะดุด brown คือทุ้มแบบลมกับฟ้าร้อง */
export function noiseBuffer(ctx: BaseAudioContext, brown: boolean): AudioBuffer {
  const n = ctx.sampleRate * 4;
  const b = ctx.createBuffer(2, n, ctx.sampleRate);
  for (let c = 0; c < 2; c++) {
    const d = b.getChannelData(c);
    let last = 0;
    for (let i = 0; i < n; i++) {
      const w = Math.random() * 2 - 1;
      last = brown ? (last + 0.02 * w) / 1.02 : w;
      d[i] = brown ? last * 3.2 : w * 0.6;
    }
    // ปลายกับต้นไล่เข้าหากัน วนแล้วไม่มีเสียงกึก
    const fade = Math.floor(ctx.sampleRate * 0.12);
    for (let i = 0; i < fade; i++) {
      const t = i / fade;
      d[n - fade + i] = d[n - fade + i]! * (1 - t) + d[i]! * t;
    }
  }
  return b;
}

/** เสียงซ่าที่วนตลอดผ่านตัวกรองหนึ่งตัว ปรับความดังกับความทุ้มแหลมได้ */
export class Bed {
  readonly gain: GainNode;
  readonly filter: BiquadFilterNode;
  private source: AudioBufferSourceNode;

  constructor(ctx: AudioContext, out: AudioNode, buffer: AudioBuffer, type: BiquadFilterType, freq: number, q: number) {
    this.source = ctx.createBufferSource();
    this.source.buffer = buffer;
    this.source.loop = true;
    this.filter = ctx.createBiquadFilter();
    this.filter.type = type;
    this.filter.frequency.value = freq;
    this.filter.Q.value = q;
    this.gain = ctx.createGain();
    this.gain.gain.value = 0;
    this.source.connect(this.filter).connect(this.gain).connect(out);
    this.source.start(0, Math.random() * 3);
  }

  /** ค่อย ๆ เลื่อนไปหาค่าใหม่ ไม่กระตุก */
  to(level: number, now: number, freq?: number) {
    this.gain.gain.setTargetAtTime(level, now, 0.35);
    if (freq) this.filter.frequency.setTargetAtTime(freq, now, 0.5);
  }
}

export interface Note {
  /** เริ่มหลังจากนี้กี่วินาที */
  at: number;
  long: number;
  from: number;
  to: number;
  level: number;
  /** สั่นเสียงกี่ครั้งต่อวินาที กับสั่นกว้างกี่เฮิรตซ์ */
  shake?: [rate: number, depth: number];
  shape?: OscillatorType;
}

/** เล่นชุดโน้ตจากทิศหนึ่ง pan ซ้ายลบ ขวาบวก */
export function sing(ctx: AudioContext, out: AudioNode, notes: Note[], pan: number, far = 0) {
  const place = ctx.createStereoPanner();
  place.pan.value = Math.max(-1, Math.min(1, pan));
  // ไกลแล้วเสียงแหลมหาย
  const soft = ctx.createBiquadFilter();
  soft.type = "lowpass";
  soft.frequency.value = 9000 - 6500 * far;
  place.connect(soft).connect(out);
  const start = ctx.currentTime + 0.02;
  let end = start;
  for (const n of notes) {
    const [o, g] = [ctx.createOscillator(), ctx.createGain()];
    const t = start + n.at;
    o.type = n.shape ?? "sine";
    o.frequency.setValueAtTime(n.from, t);
    o.frequency.exponentialRampToValueAtTime(Math.max(20, n.to), t + n.long);
    if (n.shake) {
      const [lfo, amount] = [ctx.createOscillator(), ctx.createGain()];
      lfo.frequency.value = n.shake[0];
      amount.gain.value = n.shake[1];
      lfo.connect(amount).connect(o.frequency);
      lfo.start(t);
      lfo.stop(t + n.long);
    }
    g.gain.setValueAtTime(0, t);
    g.gain.linearRampToValueAtTime(n.level, t + Math.min(0.02, n.long * 0.3));
    g.gain.setTargetAtTime(0, t + n.long * 0.55, n.long * 0.18);
    o.connect(g).connect(place);
    o.start(t);
    o.stop(t + n.long + 0.1);
    end = Math.max(end, t + n.long + 0.1);
  }
  setTimeout(() => soft.disconnect(), (end - ctx.currentTime + 0.3) * 1000);
}
