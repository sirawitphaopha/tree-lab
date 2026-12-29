// สร้างหน้าตัวอย่าง "ของในป่า" ค่าสีกับฟอนต์มาจาก src/index.css ปุ่มมาจาก src/ui/ViewBar.tsx และ src/ui/buttons.tsx
import { writeFileSync } from "node:fs";
const G = [
  [
    "สัตว์",
    [
      ["deer-m", "กวางตัวผู้"],
      ["deer-f", "กวางตัวเมีย"],
      ["rabbit", "กระต่าย"],
      ["hedgehog", "เม่น"],
      ["squirrel", "กระรอก"],
      ["bird", "นก"],
    ],
  ],
  [
    "แมลง",
    [
      ["butterfly", "ผีเสื้อ"],
      ["moth", "ผีเสื้อกลางคืน"],
      ["dragonfly", "แมลงปอ"],
      ["bee", "ผึ้ง"],
      ["firefly", "หิ่งห้อย"],
    ],
  ],
  [
    "ต้นไม้",
    [
      ["big", "ต้นใหญ่กลางลาน"],
      ["broadleaf", "ไม้ใบกว้าง"],
      ["giant", "ไม้ยางสูง"],
      ["birch", "ไม้เปลือกขาว"],
      ["umbrella", "ไม้ทรงร่ม"],
      ["blossom", "ไม้ดอก"],
      ["fir", "สน"],
      ["palm", "ปาล์ม"],
      ["bamboo", "ไผ่"],
      ["snag", "ไม้ยืนตาย"],
      ["sapling", "กล้าไม้"],
    ],
  ],
  [
    "ของบนต้นไม้",
    [
      ["nest", "รังนกกับไข่"],
      ["treefern", "เฟิร์นเกาะกิ่ง"],
      ["orchid", "กล้วยไม้"],
      ["epiphyte", "พืชต้นเล็ก"],
      ["tuft", "มอสฟู"],
      ["beard", "ฝอยลม"],
      ["bracket", "เห็ดหิ้ง"],
      ["vine", "เถาห้อย"],
    ],
  ],
  [
    "ของบนพื้นป่า",
    [
      ["cover", "ไม้คลุมดิน"],
      ["grass", "หญ้า"],
      ["weeds", "วัชพืช"],
      ["flowers", "ดอกไม้ป่า"],
      ["floorfern", "เฟิร์นพื้น"],
      ["litter", "ใบไม้แห้ง"],
      ["stone", "หิน"],
      ["mushroom", "เห็ด"],
      ["log", "ขอนไม้"],
      ["twig", "กิ่งแห้ง"],
    ],
  ],
];
const all = G.reduce((n, g) => n + g[1].length, 0);
const pic = (k) => `<img src="items/${k}.webp" alt="">`;
const chips = `<div class="chips"><button class="chip on">ทั้งหมด ${all}</button>${G.map(([n, l]) => `<button class="chip">${n} ${l.length}</button>`).join("")}</div>`;
const head = `<header class="top"><button class="chip">กลับเข้าป่า</button><h1>ของในป่า</h1>${chips}</header>`;
const card = ([k, n]) => `<button class="card">${pic(k)}<span>${n}</span></button>`;
const info = (name, group, tris) => `<h2>${name}</h2><p class="soft">${group}</p>
 <dl><div><dt>สามเหลี่ยม</dt><dd>${tris}</dd></div></dl>
 <label class="tick"><i class="box"></i>หมุนเอง</label>
 <div class="sl"><span>ทิศแสง</span><b>70°</b><i style="--at:68%"></i></div>
 <div class="sl"><span>ความสว่าง</span><b>100%</b><i style="--at:50%"></i></div>
 <div class="acts"><button class="main">ตามดูตัวจริงในป่า</button><button class="plain">บันทึกชิ้นนี้ .glb</button></div>`;
const list = G.map(
  ([n, l]) =>
    `<h3>${n}</h3><div class="mini">${l.map(([k, m]) => `<button class="${k === "rabbit" ? "sel" : ""}">${pic(k)}<span>${m}</span></button>`).join("")}</div>`,
).join("");
writeFileSync(
  new URL("gallery.html", import.meta.url),
  `<!doctype html><html lang="th"><meta charset="utf-8"><title>ตัวอย่างหน้า ของในป่า</title>
<script type="module">import "/src/fonts-for-mockup";</script>
<style>
@font-face{font-family:"Roboto Mono";src:url(/node_modules/@fontsource/roboto-mono/files/roboto-mono-latin-400-normal.woff2)}
@font-face{font-family:Sarabun;font-weight:400;src:url(/node_modules/@fontsource/sarabun/files/sarabun-thai-400-normal.woff2)}
@font-face{font-family:Sarabun;font-weight:600;src:url(/node_modules/@fontsource/sarabun/files/sarabun-thai-600-normal.woff2)}
:root{--night:#12160d;--panel:#1b2015;--raised:#272e1e;--stage:#2b3420;--line:#3b452d;--ink:#ece6d3;--soft:#b3b79c;--bark:#c9a66b;--deep:#a98a53}
*{box-sizing:border-box}body{margin:0;background:#070905;color:var(--ink);font:15px/1.6 "Roboto Mono",Sarabun,sans-serif}
button{font:inherit;color:inherit;cursor:pointer}h1,h2,h3,p,dl,dd{margin:0}
.cap{padding:34px 20px 12px;font-size:20px;font-weight:600;color:#fff}.cap small{display:block;font-size:15px;font-weight:400;color:var(--soft)}
.screen{width:100%;background:var(--night);position:relative;overflow:hidden;border-block:1px solid var(--line)}
.fixed{height:1387px}
.chip{min-height:40px;padding:0 13px;border:1px solid var(--line);border-radius:6px;background:#12160dbf;font-size:14px;white-space:nowrap}
.chip:hover,.card:hover,.mini button:hover{border-color:var(--deep);background:#33402a}.chip.on{background:var(--bark);border-color:var(--bark);color:var(--night)}
.top{display:flex;align-items:center;gap:16px;padding:12px 20px;border-bottom:1px solid var(--line);background:var(--panel)}
h1{font-size:20px;color:var(--bark)}.chips{display:flex;gap:8px;margin-left:auto}
.sec{padding:18px 20px 4px}.sec h2{font-size:16px;color:var(--bark);margin-bottom:10px}
.grid{display:grid;grid-template-columns:repeat(auto-fill,minmax(230px,1fr));gap:12px}
.card{padding:0;border:1px solid var(--line);border-radius:8px;background:var(--stage);overflow:hidden;display:grid}
.card img{width:100%;aspect-ratio:1;display:block}.card span{padding:8px 12px;background:var(--raised);text-align:left}
.dim{position:absolute;inset:0;background:#070905c4;display:grid;place-items:center}
.win{width:1560px;height:1080px;display:grid;grid-template-columns:1fr 380px;border:1px solid var(--line);border-radius:10px;overflow:hidden;background:var(--panel)}
.view{background:var(--stage);position:relative;display:grid;place-items:center;overflow:hidden;min-width:0;min-height:0}.view img{height:100%;max-width:100%;object-fit:contain;min-height:0;mask:linear-gradient(to right,#0000,#000 14%,#000 86%,#0000),linear-gradient(#0000,#000 6%,#000 88%,#0000);mask-composite:intersect}
.view .hint{position:absolute;left:14px;bottom:10px;font-size:13px;color:var(--soft)}
.nav{position:absolute;top:50%;translate:0 -50%}.nav.l{left:14px}.nav.r{right:14px}
.info{padding:20px;display:flex;flex-direction:column;gap:14px;min-width:0}.info h2{font-size:22px;color:var(--ink)}.soft{color:var(--soft);margin-top:-12px}
dl div{display:flex;justify-content:space-between;border-block:1px solid var(--line);padding:8px 0}dt{color:var(--soft)}
.tick{display:flex;gap:10px;align-items:center}.box{width:18px;height:18px;border-radius:3px;background:var(--bark)}
.sl{display:grid;grid-template-columns:1fr auto}.sl b{font-weight:400;font-size:13px;color:var(--soft)}.sl i{grid-column:1/-1;height:4px;margin:10px 0;border-radius:2px;background:linear-gradient(to right,var(--bark) var(--at),var(--line) var(--at));position:relative}.sl i:after{content:"";position:absolute;left:var(--at);top:-7px;width:18px;height:18px;margin-left:-9px;border-radius:50%;background:var(--bark);border:3px solid var(--panel);box-shadow:0 0 0 1px var(--bark)}
.acts{margin-top:auto;display:grid;gap:10px}.main,.plain{min-height:46px;border-radius:6px;border:1px solid var(--bark);background:var(--bark);color:var(--night);font-weight:600}.plain{background:var(--raised);border-color:var(--line);color:var(--ink);font-weight:400}
.x{position:absolute;right:14px;top:12px}
.split{display:grid;grid-template-columns:440px 1fr 340px;height:calc(100% - 65px)}.side{overflow:hidden;border-right:1px solid var(--line);background:var(--panel);padding:4px 14px}
.side h3{font-size:15px;color:var(--bark);margin:12px 0 6px}.mini{display:grid;grid-template-columns:repeat(4,1fr);gap:6px}.mini button{padding:0;border:1px solid var(--line);border-radius:6px;overflow:hidden;background:var(--stage)}.mini img{width:100%;display:block}.mini span{display:block;font-size:12px;padding:2px 4px 4px;background:var(--raised);white-space:nowrap;overflow:hidden}.mini .sel{border-color:var(--bark);box-shadow:0 0 0 1px var(--bark)}
.split .info{border-left:1px solid var(--line);background:var(--panel)}
.strip{height:150px;background:url(items/forest.jpg) 0 0/100% auto}.strip .go{position:absolute;right:466px;top:14px;background:var(--bark);color:var(--night);border-color:var(--bark);font-weight:600}
</style>
<div class="cap">ทางเข้า<small>ปุ่มสีทอง "ของในป่า" ข้างตัวเลข FPS ในหน้าป่าเดิม</small></div>
<div class="screen strip" id="entry"><button class="chip go">ของในป่า</button></div>
<div class="cap">แบบ 1 ตู้โชว์<small>เห็นทุกชิ้นเป็นการ์ดในหน้าเดียว เลื่อนลงดูต่อได้</small></div>
<div class="screen" id="one">${head}${G.map(([n, l]) => `<section class="sec"><h2>${n}</h2><div class="grid">${l.map(card).join("")}</div></section>`).join("")}<div style="height:20px"></div></div>
<div class="cap">แบบ 1 หลังกดการ์ด<small>ชิ้นนั้นเด้งขึ้นมาใหญ่ ลากหมุนดูรอบตัวได้</small></div>
<div class="screen fixed" id="onebig">${head}<section class="sec"><h2>${G[0][0]}</h2><div class="grid">${G[0][1].map(card).join("")}</div></section><section class="sec"><h2>${G[1][0]}</h2><div class="grid">${G[1][1].map(card).join("")}</div></section>
<div class="dim"><div class="win"><div class="view">${pic("deer-m")}<button class="chip nav l">ก่อนหน้า</button><button class="chip nav r">ถัดไป</button><span class="hint">ลากหมุน ล้อเมาส์ซูม</span><button class="chip x">ปิด</button></div><aside class="info">${info("กวางตัวผู้", "สัตว์", "45,632")}</aside></div></div></div>
<div class="cap">แบบ 2 รายชื่อข้าง จอใหญ่กลาง<small>เลือกจากซ้าย ดูชิ้นใหญ่ตรงกลางตลอด ไม่มีหน้าต่างเด้ง</small></div>
<div class="screen fixed" id="two"><header class="top"><button class="chip">กลับเข้าป่า</button><h1>ของในป่า</h1></header><div class="split"><div class="side">${list}</div><div class="view">${pic("rabbit")}<span class="hint">ลากหมุน ล้อเมาส์ซูม</span></div><aside class="info">${info("กระต่าย", "สัตว์", "28,772")}</aside></div></div>
<div style="height:40px"></div>`.replace(/<script type="module">.*?<\/script>\n/, ""),
);
