// ถ่ายโมเดลจากหน้าของในป่าสี่มุม เปิดหน้าเว็บทดสอบ รอโหลดเสร็จราว 30 วินาที แล้วรันในคอนโซลของแท็บนั้น
//   const { shoot } = await import("/models/butterflies/tools/shoot.js?v=1"); await shoot("machaon");
// ภาพออกที่โฟลเดอร์ shots ของ /api/devshot ชื่อ machaon-1 กางบนปีก · -2 กางใต้ปีก · -3 หุบ · -4 บิน
const wait = (ms) => new Promise((r) => setTimeout(r, ms));
// act 0 กาง 2 บิน 3 หุบ
const VIEWS = [
  { act: 0, clock: 0, dir: [0, 1, -0.02], up: [0, 0, 1], far: 2.4 },
  { act: 0, clock: 0, dir: [0, -1, -0.02], up: [0, 0, 1], far: 2.4 },
  { act: 3, clock: 0, dir: [1, 0.02, 0], up: [0, 1, 0], far: 1.9 },
  { act: 2, clock: 0.06, dir: [0.75, 0.35, 0.7], up: [0, 1, 0], far: 1.8 },
];

/** จุดที่ไกลกลางภาพที่สุด 1 คือชิดขอบภาพจัตุรัสพอดี */
function spill(st, V) {
  let most = 0;
  const p = new V();
  st.model.group.traverse((o) => {
    if (!o.isMesh || !o.visible) return;
    const at = o.geometry.attributes.position;
    for (let i = 0; i < at.count; i += 3) {
      p.fromBufferAttribute(at, i).applyMatrix4(o.matrixWorld).project(st.camera);
      most = Math.max(most, Math.abs(p.x) * st.camera.aspect, Math.abs(p.y));
    }
  });
  return most;
}

export async function shoot(name, views = [1, 2, 3, 4], size = 1000) {
  const root = document.querySelector("[data-gallery]");
  const st = window.stand;
  if (!root || !st) throw new Error("หน้ายังโหลดไม่เสร็จ");
  const V = st.camera.position.constructor;
  const before = st.model;
  const button = root.querySelector(`[data-piece="butterfly-${name}"]`);
  if (!button) throw new Error(`ไม่มี ${name} ในรายชื่อ`);
  // ตัวที่เปิดค้างอยู่กดแล้วไม่โหลดใหม่ ตัวอื่นรอจนโมเดลเปลี่ยนจริง
  const same = button.getAttribute("aria-current") === "true" || button.getAttribute("aria-pressed") === "true";
  button.click();
  const loading = () => (!same && st.model === before) || !st.model || root.querySelector("main [role=status]");
  for (let i = 0; i < 1200 && loading(); i++) await wait(50);
  if (loading()) throw new Error(`${name} โหลดไม่เสร็จในหนึ่งนาที`);
  await wait(100);
  // แสงเดียวกันทุกตัวจะได้เทียบกันได้ เสร็จแล้วคืนค่าที่ผู้ใช้ตั้งไว้
  const look = st.look;
  st.setLook({ ...look, turn: 70, bright: 1, spin: false, back: "mist" });
  [...root.querySelectorAll("button")].find((b) => b.textContent.trim() === "กางปีก").click();
  st.model.move(0, 0);
  const wide = st.model.box.getSize(new V());
  for (const n of views) {
    const { act, clock, dir, up, far } = VIEWS[n - 1];
    // ตัวที่กระพือเร็วยกปีกเสร็จก่อนตัวอื่น ถอยเวลาจนเจอจังหวะที่ปีกยังยกอยู่
    let t = clock;
    st.model.move(t, act);
    const fore = st.model.group.getObjectByName("fore-L");
    while (act === 2 && t > 0.01 && fore.rotation.z < 0.6) st.model.move((t -= 0.005), act);
    st.model.group.updateMatrixWorld(true);
    const box = st.model.box.clone().makeEmpty();
    st.model.group.traverse((o) => {
      if (o.isMesh && o.visible && !o.name.startsWith("legs")) box.expandByObject(o, true);
    });
    const at = box.getCenter(st.controls.target);
    let d = Math.max(wide.x, wide.z) * far;
    st.camera.up.set(...up);
    // ปีกหรือหางล้นขอบภาพ ถอยกล้องจนพอดี
    for (let i = 0; i < 4; i++) {
      st.camera.near = d / 60;
      st.camera.updateProjectionMatrix();
      st.camera.position.copy(at).add(new V(...dir).normalize().multiplyScalar(d));
      st.camera.lookAt(at);
      st.camera.updateMatrixWorld();
      const over = spill(st, V) / 0.97;
      if (over <= 1) break;
      d *= over * 1.005;
    }
    st.renderer.shadowMap.needsUpdate = true;
    st.draw();
    const v = st.canvas;
    const c = document.createElement("canvas");
    c.width = c.height = size;
    c.getContext("2d").drawImage(v, (v.width - v.height) / 2, 0, v.height, v.height, 0, 0, size, size);
    const body = JSON.stringify({ name: `${name}-${n}.png`, data: c.toDataURL("image/png") });
    await fetch("/api/devshot", { method: "POST", body });
    st.camera.up.set(0, 1, 0);
  }
  st.setLook(look);
  return `ถ่าย ${name} ${views.length} มุม`;
}
