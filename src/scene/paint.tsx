// วาดผิวดินด้วยแคนวาส ไม่ใช้ไฟล์ภาพ

function sheet(w: number, h: number) {
  const c = document.createElement("canvas");
  c.width = w;
  c.height = h;
  const g = c.getContext("2d", { willReadFrequently: true });
  if (!g) throw new Error("เบราว์เซอร์วาดผิวดินไม่ได้");
  return { c, g };
}

/** ตัวสุ่มที่ให้ผลเดิมทุกครั้ง ผิวดินจึงไม่เปลี่ยนตอนรีเฟรช */
function dice(seed: number) {
  let s = seed;
  return (a = 0, b = 1) => {
    s = (Math.imul(s, 1664525) + 1013904223) >>> 0;
    return a + ((s / 4294967296) * (b - a));
  };
}

export function paintSoil() {
  const { c, g } = sheet(1024, 1024);
  const r = dice(5);
  g.fillStyle = "#2f2717";
  g.fillRect(0, 0, 1024, 1024);
  for (let i = 0; i < 17000; i++) {
    const [x, y, s] = [r(0, 1024), r(0, 1024), r(1, 7)];
    g.fillStyle = `hsl(${r(28, 48)} ${r(22, 42)}% ${r(7, 27)}% / .5)`;
    for (const dx of [-1024, 0, 1024])
      for (const dy of [-1024, 0, 1024]) {
        // วาดซ้ำอีกฝั่งเฉพาะเม็ดที่คร่อมขอบ ลายจึงต่อกันสนิท
        if (Math.abs(x + dx - 512) > 520 || Math.abs(y + dy - 512) > 520) continue;
        g.beginPath();
        g.ellipse(x + dx, y + dy, s, s * 0.45, r(0, 3), 0, Math.PI * 2);
        g.fill();
      }
  }
  return c;
}
