import type { Stand } from "../scene/stand";
import { PIECES } from "../ui/items";
import { page } from "./probe";
import { now, rest, type Checker } from "./run";

// ชุดตรวจหน้าของในป่า กดปุ่มจริงทุกชิ้น ทุกท่า เรียกจาก run.tsx

const room = () => document.querySelector<HTMLElement>("[data-gallery]");
const press = (name: string) => {
  const b = [...(room() ?? document).querySelectorAll<HTMLButtonElement>("button")].find(
    (x) => x.innerText.trim() === name,
  );
  b?.click();
  return !!b;
};
const stand = () => (window as unknown as { stand: Stand }).stand;

/** สัดส่วนจุดที่ไม่ใช่สีพื้นหลัง วัดจากภาพที่วาดจริง */
function filled(): number {
  const { width: w, height: h, data } = stand().picture();
  const back = [data[0]!, data[1]!, data[2]!];
  let n = 0;
  for (let i = 0; i < data.length; i += 16)
    if (Math.abs(data[i]! - back[0]!) + Math.abs(data[i + 1]! - back[1]!) + Math.abs(data[i + 2]! - back[2]!) > 24) n++;
  return n / ((w * h) / 4);
}

/** รอจนเงื่อนไขเป็นจริง เครื่องกำลังทำงานหนักจะได้ไม่ฟ้องผิด */
async function until(done: () => boolean, most: number) {
  const t = now();
  while (!done()) {
    if (now() - t > most) return false;
    await rest(40);
  }
  return true;
}

/** รอจนเบราว์เซอร์วาดภาพถัดไปจริง */
const drawn = () => new Promise((done) => requestAnimationFrame(done));

async function settled(most = 15_000) {
  const t = now();
  await rest(30);
  while (now() - t < most) {
    if (!room()?.querySelector("main [role=status]")) return true;
    await rest(25);
  }
  return false;
}

/** ท่าผีเสื้อที่เคยผิด ขาต้องพับตอนบิน และตอนหุบปีกหน้าต้องลู่ไปหลังปีกหลัง */
function posture(act: number): string[] {
  const g = stand().model?.group;
  const [legs, tucked] = [g?.getObjectByName("legs"), g?.getObjectByName("legs-up")];
  const [fore, hind] = [g?.getObjectByName("fore-L"), g?.getObjectByName("hind-L")];
  if (!legs || !tucked || !fore || !hind) return ["ชิ้นส่วนไม่ครบ ต้องมีขาสองแบบกับปีกสี่ข้าง"];
  const bad = [];
  if (legs.visible !== (act !== 2) || tucked.visible !== (act === 2)) bad.push("ขาไม่ตรงกับท่า");
  if (act === 3 && fore.rotation.y < hind.rotation.y + 0.2) bad.push("หุบปีกแล้วปีกหน้าไม่ลู่ไปข้างหลัง");
  if (fore.rotation.z <= hind.rotation.z) bad.push("ปีกหน้าไม่อยู่เหนือปีกหลัง ปีกจะทะลุกัน");
  return bad;
}

export async function gallery(c: Checker) {
  const fault = (where: string, what: string) => c.report.faults.push({ where: `ของในป่า ${where}`, what });
  if (!press("ของในป่า") || !(await settled())) return void fault("เปิดหน้า", "กดปุ่มแล้วหน้าไม่ขึ้น");
  let [acts, least] = [0, 1];
  const look = async (where: string) => {
    c.report.checks++;
    let part = filled();
    // หิ่งห้อยกะพริบ รอบหนึ่งยาวไม่ถึงสี่วินาที ดับอยู่ให้รอจนสว่าง
    for (const t = now(); part < 0.002 && now() - t < 4000; part = filled()) await rest(60);
    least = Math.min(least, part);
    if (part < 0.002) fault(where, `ไม่เห็นของบนแท่น มีแค่ ${(part * 100).toFixed(2)}% ของภาพ`);
    for (const what of [...page(), ...c.errors.splice(0)]) fault(where, what);
    c.say(`ของในป่า ${where}`);
  };
  for (const p of PIECES) {
    room()?.querySelector<HTMLButtonElement>(`[data-piece="${p.key}"]`)?.click();
    if (!(await settled())) fault(p.label, "ปั้นไม่เสร็จใน 15 วินาที");
    if (room()?.querySelector("aside h2")?.textContent !== p.label) fault(p.label, "กดแล้วชื่อบนจอไม่ตรง");
    await look(p.label);
    for (const a of p.acts ?? []) {
      if (!press(a.label)) fault(p.label, `ไม่มีปุ่มท่า ${a.label}`);
      await rest(120);
      await look(`${p.label} ${a.label}`);
      if (p.source.from === "file") {
        // หน้าต่างโดนบังแล้วเบราว์เซอร์หยุดวาด โมเดลค้างท่าเดิม ต้องรอภาพใหม่สองภาพก่อนตัดสิน
        await drawn();
        await drawn();
        for (const what of posture(a.value)) fault(`${p.label} ${a.label}`, what);
      }
      acts++;
    }
    if (p.source.from === "file") {
      const tick = [...(room()?.querySelectorAll<HTMLInputElement>("aside input[type=checkbox]") ?? [])].find((x) =>
        x.closest("label")?.innerText.startsWith("ตัวเบา"),
      );
      const heavy = room()?.querySelector("aside .tabular-nums")?.textContent;
      if (!tick) fault(p.label, "ไม่มีช่องสลับตัวเบา");
      else {
        const was = tick.checked;
        if (was) tick.click();
        tick.click();
        await settled();
        await look(`${p.label} ตัวเบา`);
        if (!was && room()?.querySelector("aside .tabular-nums")?.textContent === heavy)
          fault(p.label, "สลับตัวเบาแล้วโมเดลไม่เปลี่ยน");
        if (!was) tick.click();
        await settled();
      }
    }
    if (p.varied) {
      const before = stand().picture().data;
      const old = stand().model;
      press("สุ่มตัวอื่นของชนิดนี้");
      await settled();
      // แมลงขยับปีกเอง ภาพเปลี่ยนอยู่แล้ว ต้องดูด้วยว่าเป็นโมเดลตัวใหม่
      const changed = () => {
        if (stand().model === old) return false;
        const after = stand().picture().data;
        return !before.every((v, i) => v === after[i]);
      };
      if (!(await until(changed, 3000))) fault(p.label, "สุ่มแล้วได้ตัวเดิม");
    }
  }
  // ปุ่มพื้นหลังทุกปุ่มต้องเปลี่ยนสีภาพจริง แล้วกลับไปสีเดิมได้
  room()?.querySelector<HTMLButtonElement>('[data-piece="butterfly-blue"]')?.click();
  await settled();
  const seen = new Set<string>();
  const shades = [...(room()?.querySelectorAll<HTMLButtonElement>('[aria-label="พื้นหลัง"] button') ?? [])];
  const first = shades.find((b) => b.ariaPressed === "true");
  for (const b of shades) {
    b.click();
    await rest(120);
    await look(`พื้นหลัง ${b.innerText}`);
    seen.add(stand().picture().data.slice(0, 3).join());
  }
  if (shades.length < 2 || seen.size !== shades.length)
    fault("พื้นหลัง", `มี ${shades.length} ปุ่ม แต่ภาพเปลี่ยนแค่ ${seen.size} สี`);
  first?.click();
  await rest(60);
  // พิสูจน์ว่าตัววัดจับแท่นว่างได้
  stand().hide(true);
  if (filled() >= 0.002) fault("พิสูจน์ตัวตรวจ", "แท่นว่างแต่ตัววัดบอกว่ามีของ");
  stand().hide(false);
  const waiting = PIECES.filter((p) => !room()?.querySelector(`[data-piece="${p.key}"] img`));
  if (waiting.length) fault("รายชื่อ", `ภาพเล็กไม่ขึ้น ${waiting.map((p) => p.label).join(" ")}`);
  room()?.querySelector<HTMLButtonElement>('[data-piece="rabbit"]')?.click();
  await settled();
  press("ตามดูตัวจริงในป่า");
  await rest(200);
  if (document.querySelector("main p[role=status]")) fault("ตามดูตัวจริง", "กลับเข้าป่าแล้วหาตัวไม่เจอ");
  const frames = c.s.frames;
  if (!(await until(() => !room() && c.s.frames - frames >= 3, 5000))) fault("ปิดหน้า", "กลับมาแล้วป่าไม่เดินต่อ");
  c.report.notes.push(`ของในป่า ${PIECES.length} ชิ้น ${acts} ท่า ชิ้นที่กินพื้นที่น้อยสุด ${(least * 100).toFixed(1)}% ของภาพ`);
}
