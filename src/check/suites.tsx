import { ANIMALS, FLOOR_KEYS, TREE_KEYS } from "../engine/types";
import { FIRST_LOOK, type Look } from "../scene/look";
import { HOURS, SEASONS, VIEWS, WEATHERS } from "../ui/controls";
import { changedPixels, page, probe, read, still } from "./probe";
import { edition, now, rest, type Checker } from "./run";
import { show } from "./show";

// ชุดตรวจแต่ละชุด เรียกจาก run.tsx

/** พิสูจน์ว่าตัวตรวจจับของพังได้ ทำพังแล้วคืนทุกอย่าง */
export async function prove(c: Checker) {
  const s = c.s;
  const caught: [string, boolean][] = [];
  const has = (list: string[], word: string) => list.some((x) => x.includes(word));
  show(s, 9.5, "clear", "photo");
  caught.push(["ฉากปกติต้องไม่ฟ้อง", probe(s, "day").length === 0]);

  s.scene.traverse((o) => (o.userData.seen = o.visible));
  s.scene.visible = false;
  caught.push(["จอว่าง", has(probe(s, "day"), "จอ")]);
  s.scene.visible = true;

  const wood = s.tree.children[0] as unknown as { geometry: { boundingBox: { max: { y: number } } } };
  const top = wood.geometry.boundingBox.max.y;
  wood.geometry.boundingBox.max.y = 300;
  caught.push(["ต้นสูงผิดปกติ", has(probe(s, "day"), "ขนาดต้น")]);
  wood.geometry.boundingBox.max.y = top;

  const label = document.querySelector<HTMLElement>("aside h2 button")!;
  const text = label.firstChild!;
  const was = text.textContent;
  text.textContent = "NaN";
  caught.push(["ค่าเพี้ยนบนจอ", has(page(), "NaN")]);
  text.textContent = was;

  const wide = document.createElement("div");
  wide.style.cssText = "position:absolute;left:0;top:0;height:1px;width:5000px";
  document.body.append(wide);
  caught.push(["หน้าเว็บล้น", has(page(), "ล้นข้าง")]);
  wide.remove();

  const before = c.errors.length;
  console.error("ทดสอบตัวตรวจ");
  caught.push(["ข้อผิดพลาดในคอนโซล", c.errors.length === before + 1]);
  c.errors.length = 0;

  for (const [name, ok] of caught) if (!ok) c.report.faults.push({ where: "พิสูจน์ตัวตรวจ", what: `จับไม่ได้ ${name}` });
  c.report.notes.push(`ตัวตรวจจับของพังได้ ${caught.filter(([, ok]) => ok).length} จาก ${caught.length} แบบ`);
}

/** ทุกค่าที่มีในป่าต้องมีแถบให้ปรับ */
export async function bars(c: Checker) {
  for (const b of document.querySelectorAll<HTMLButtonElement>('aside h2 button[aria-expanded="false"]')) b.click();
  await rest(60);
  const shown = new Set(
    [...document.querySelectorAll<HTMLInputElement>("input[data-slider]")].map((e) => e.dataset.slider),
  );
  const need = [
    ...TREE_KEYS,
    ...FLOOR_KEYS,
    ...Object.keys(FIRST_LOOK).filter((k) => typeof FIRST_LOOK[k as keyof Look] === "number"),
  ].filter((k) => k !== "seed");
  for (const k of new Set(need)) if (!shown.has(k)) c.report.faults.push({ where: "แถบปรับ", what: `ไม่มีแถบของ ${k}` });
  c.report.notes.push(`แถบปรับทั้งหมด ${document.querySelectorAll("input[data-slider]").length} แถบ`);
}

/** เลื่อนทุกแถบไปต่ำสุดและสูงสุด แถบที่ต้องปั้นใหม่ต้องเห็นว่าของในฉากเปลี่ยนจริง */
export async function ends(c: Checker, only?: "look" | "shape" | "floor") {
  const live = new Set(Object.keys(FIRST_LOOK));
  const sections = [...document.querySelectorAll("aside section")];
  for (const sec of sections) {
    const title = sec.querySelector("h2")?.textContent ?? "";
    const keys = [...sec.querySelectorAll<HTMLInputElement>("input[data-slider]")].map((e) => e.dataset.slider!);
    for (const key of keys) {
      const kind = title === "พื้นป่า" ? "floor" : live.has(key) ? "look" : "shape";
      if (only && kind !== only) continue;
      const el = c.bar(key, title);
      if (!el) continue;
      const start = el.valueAsNumber;
      for (const end of [Number(el.min), Number(el.max)]) {
        const where = `${title} · ${el.closest("label")?.innerText.split("\n")[0] ?? key} = ${end}`;
        const before = edition(c.s);
        const same = el.valueAsNumber === end;
        await c.drag(el, end);
        if (Math.abs((c.bar(key, title)?.valueAsNumber ?? NaN) - end) > 1e-6)
          c.report.faults.push({ where, what: "เลื่อนแล้วแถบไม่อยู่ที่ค่าที่ตั้ง" });
        if (kind === "look") {
          c.s.world.settle();
        } else if (!same && !(await c.changed(before))) c.report.faults.push({ where, what: "เลื่อนแล้วของในฉากไม่เปลี่ยน" });
        c.look(where, ["hour", "sun", "shade", "moon", "fog", "cloud", "rain"].includes(key) ? "any" : "day");
      }
      const before = edition(c.s);
      const moved = el.valueAsNumber !== start;
      await c.drag(el, start);
      if (kind !== "look" && moved) await c.changed(before);
    }
  }
  await c.idle();
}

/** ทุกอากาศ คูณทุกเวลา คูณทุกฤดู */
export async function skies(c: Checker) {
  let n = 0;
  for (const w of WEATHERS)
    for (const h of HOURS)
      for (const f of SEASONS) {
        show(c.s, h.value, w.value, "photo", { season: f.value });
        const dark = h.value > 20 ? "night" : h.value < 7 || w.value === "storm" ? "night" : "day";
        c.look(`${w.label} ${h.label} ฤดู${f.label}`, dark);
        if (++n % 4 === 0) await rest();
      }
  c.report.notes.push(`อากาศ เวลา ฤดู ${n} แบบ`);
}

/** แถบที่ปรับแล้วต้องเห็นผล หยุดเวลาไว้แล้วเทียบภาพที่ค่าต่ำสุดกับสูงสุด */
export async function effects(c: Checker) {
  const night: Partial<Look> = { hour: 22 };
  const cases: [key: keyof Look, low: number, high: number, more?: Partial<Look>][] = [
    ["hour", 8, 16],
    ["sunTurn", -90, 70],
    ["sun", 0, 2],
    ["moon", 0, 3, night],
    ["stars", 0, 2, night],
    ["shade", 0, 2.5],
    ["rays", 0, 3],
    ["season", 1, 2],
    ["petals", 0, 2, { season: 0 }],
    ["bare", 0, 1, { season: 3 }],
    ["cloud", 0, 1],
    ["rain", 0, 1],
    ["gust", 0, 4],
    ["fog", 0, 1],
    ["mist", 0, 2, { hour: 6.3 }],
    ["wet", 0, 1],
    ["snow", 0, 1],
    ["deep", 0, 2],
    ["rainbow", 0, 1],
    ["butterflies", 0, 2],
    ["bees", 0, 2],
    ["dragonflies", 0, 2],
    ["fireflies", 0, 2, night],
    ["birds", 0, 2],
    ["squirrels", 0, 2, { season: 3 }],
    ["rabbits", 0, 2],
    ["hedgehogs", 0, 2, { season: 3, deep: 0.3 }],
    ["deer", 0, 2],
    ["dust", 0, 2],
    ["chips", 0, 2],
    ["falling", 0, 2],
  ];
  const least: string[] = [];
  const s = c.s;
  const beasts = [
    "butterflies",
    "bees",
    "dragonflies",
    "fireflies",
    "birds",
    "squirrels",
    "rabbits",
    "hedgehogs",
    "deer",
  ];
  // ปิดสัตว์ทุกชนิด เปิดเฉพาะตัวที่กำลังวัด ไม่งั้นตัวอื่นเดินแล้วนับเป็นผลของแถบ
  const empty = Object.fromEntries(beasts.map((k) => [k, 0])) as Partial<Look>;
  const shot = (key: keyof Look, v: number, more: Partial<Look>) => {
    show(s, 9.5, "clear", "photo", { volume: 0, ...empty, ...more, [key]: v });
    // ให้สัตว์โผล่หรือหายจนครบก่อนถ่าย
    for (let i = 0; i < 50; i++) s.world.tick(0.1, now(), s.camera);
    s.world.pin(100);
    const at = now();
    s.draw(at);
    s.world.pin(100);
    return still(s, at);
  };
  const twice = changedPixels(shot("wet", 0, {}), shot("wet", 0, {}));
  // การ์ดจอวาดภาพเดิมซ้ำโดยไม่แตะค่าใดเลยยังต่างกันได้ วัดแล้วมากสุด 11 จุดจาก 2.8 ล้าน
  if (twice > 20) c.report.faults.push({ where: "พิสูจน์ชุดเทียบภาพ", what: `ค่าเดิมถ่ายสองครั้งต่างกัน ${twice} จุด` });
  c.report.notes.push(`ถ่ายซ้ำค่าเดิมต่างกัน ${twice} จุด`);
  for (const [key, low, high, more] of cases) {
    const n = changedPixels(shot(key, low, more ?? {}), shot(key, high, more ?? {}));
    c.report.checks++;
    if (n < 60) c.report.faults.push({ where: `ผลของ ${key}`, what: `เลื่อนจาก ${low} ไป ${high} แล้วภาพต่างแค่ ${n} จุด` });
    least.push(`${key} ${n > 9999 ? `${Math.round(n / 1000)} พัน` : n}`);
    c.say(`ผลของ ${key}`);
    await rest();
  }
  c.report.notes.push(`จุดภาพที่เปลี่ยน ${least.join(" · ")}`);
}

/** ทุกมุมกล้อง กับตามสัตว์ทุกชนิด ทั้งวันธรรมดาและหิมะท่วม */
export async function views(c: Checker) {
  for (const more of [{}, { season: 3, snow: 1, deep: 2 }] as Partial<Look>[]) {
    const tag = more.deep ? "หิมะท่วม" : "แดดออก";
    for (const v of VIEWS) {
      show(c.s, 9.5, "clear", v.value, more);
      await rest(20);
      c.look(`มุม ${v.label} ${tag}`);
    }
    show(c.s, 9.5, "clear", "photo", { ...more, rabbits: 2, hedgehogs: 2, deer: 2, squirrels: 2, birds: 2 });
    for (let i = 0; i < 60; i++) c.s.world.tick(0.1, now(), c.s.camera);
    for (const a of ANIMALS) {
      if (!c.s.follow(a)) c.report.faults.push({ where: `ตาม ${a} ${tag}`, what: "ไม่มีตัวให้ตาม" });
      for (let i = 0; i < 40; i++) {
        c.s.world.tick(0.05, now(), c.s.camera);
        if (i % 10 === 9) c.look(`ตาม ${a} ${tag}`, "night");
      }
      await rest();
    }
  }
}

/** ปุ่มทุกปุ่มและช่องติ๊กทุกช่อง เว้นปุ่มบันทึกไฟล์กับปุ่มที่ทดสอบแยก */
export async function buttons(c: Checker) {
  const skip = /บันทึก|คืนค่า|ของในป่า/;
  const names = [...document.querySelectorAll<HTMLButtonElement>("main button, aside button:not([aria-expanded])")]
    .map((b) => b.innerText.trim())
    .filter((t) => t && !skip.test(t));
  for (const name of names) {
    const b = [...document.querySelectorAll<HTMLButtonElement>("button")].find((x) => x.innerText.trim() === name);
    if (!b) {
      // ปุ่มเสียงเปลี่ยนชื่อตามสถานะ
      if (!name.startsWith("เสียง")) c.report.faults.push({ where: `ปุ่ม ${name}`, what: "หายไประหว่างตรวจ" });
      continue;
    }
    b.click();
    await rest(name.startsWith("สุ่ม") ? 1600 : 40);
    c.look(`ปุ่ม ${name}`, "any");
  }
  for (const t of document.querySelectorAll<HTMLInputElement>('aside input[type="checkbox"]')) {
    const name = t.closest("label")?.innerText ?? "ช่องติ๊ก";
    for (let k = 0; k < 2; k++) {
      t.click();
      await rest(60);
      c.look(`ติ๊ก ${name} ${t.checked ? "เปิด" : "ปิด"}`, "any");
    }
  }
  await c.idle();
  // ชุดนี้กดปุ่มเทียบภาพค้างไว้ ปิดคืน
  [...document.querySelectorAll<HTMLButtonElement>('main button[aria-pressed="true"]')]
    .find((b) => b.innerText.includes("เทียบภาพ"))
    ?.click();
}

/** ปล่อยให้เวลา ฤดู อากาศเดินเองหลายสิบนาทีจำลอง */
export async function longRun(c: Checker) {
  const s = c.s;
  show(s, 5, "clear", "photo", {
    clockRuns: true,
    seasonRuns: true,
    weatherRuns: true,
    clock: 40,
    seasonPace: 8,
    rabbits: 2,
    deer: 2,
    squirrels: 2,
    hedgehogs: 2,
    birds: 2,
  });
  const seen = new Set<string>();
  s.world.clocks.onAuto = (a) => void (a.weather && seen.add(a.weather));
  let t = now();
  for (let i = 0; i < 9000; i++) {
    t += 100;
    s.world.tick(0.1, t, s.camera);
    if (i % 450 === 449) {
      c.look(`ปล่อยเดินเอง นาทีที่ ${Math.round(i / 600)}`, "night");
      await rest();
    }
  }
  if (seen.size < 6) c.report.faults.push({ where: "ปล่อยเดินเอง", what: `อากาศเปลี่ยนแค่ ${seen.size} แบบ` });
  c.report.notes.push(`ปล่อยเดินเอง 15 นาทีจำลอง อากาศเปลี่ยนครบ ${seen.size} แบบ`);
}

/** ทุกแถบสูงสุดพร้อมกัน แล้วต่ำสุดพร้อมกัน รอจนปั้นละเอียดเสร็จ */
export async function everything(c: Checker) {
  for (const side of ["max", "min"] as const) {
    for (const el of document.querySelectorAll<HTMLInputElement>("input[data-slider]"))
      await c.drag(el, Number(el[side]));
    await rest(500);
    if (!(await c.idle(90_000))) c.report.faults.push({ where: `ทุกแถบ ${side}`, what: "ปั้นไม่เสร็จใน 90 วินาที" });
    c.s.world.settle();
    // ให้สัตว์เดินบนพื้นใหม่สักพักก่อนวัด
    for (let i = 0; i < 200; i++) c.s.world.tick(0.05, now(), c.s.camera);
    c.look(side === "max" ? "ทุกแถบสูงสุดพร้อมกัน" : "ทุกแถบต่ำสุดพร้อมกัน", "any");
    const n = c.s.count();
    c.report.notes.push(
      `${side === "max" ? "สูงสุด" : "ต่ำสุด"} พร้อมกัน ${Math.round(n.all / 1000)} พันสามเหลี่ยม วาดหนึ่งภาพ ${frame(c).toFixed(0)} มิลลิวินาที`,
    );
  }
}

/** เวลาวาดหนึ่งภาพจริงจนการ์ดจอทำเสร็จ */
export function frame(c: Checker) {
  const t = now();
  for (let i = 0; i < 8; i++) read(c.s);
  return (now() - t) / 8;
}
