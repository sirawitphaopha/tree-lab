import type * as THREE from "three";

/** ฤดูเป็นตัวเลขไล่ต่อกัน 0 ใบไม้ผลิ 1 ร้อน 2 ใบไม้ร่วง 3 หนาว 4 กลับมาใบไม้ผลิ */
export function weighSeasons(season: number, out: THREE.Vector4) {
  const at = ((season % 4) + 4) % 4;
  const near = (k: number) => {
    const gap = Math.abs(at - k);
    return Math.max(0, 1 - Math.min(gap, 4 - gap));
  };
  return out.set(near(0), near(1), near(2), near(3));
}

const NAMES = ["ใบไม้ผลิ", "ร้อน", "ใบไม้ร่วง", "หนาว"];
export function seasonText(v: number) {
  const at = ((v % 4) + 4) % 4;
  const [from, part] = [Math.floor(at), at % 1];
  if (part < 0.13) return NAMES[from]!;
  if (part > 0.87) return NAMES[(from + 1) % 4]!;
  return `${NAMES[from]} ไป ${NAMES[(from + 1) % 4]}`;
}

type Swap = [find: string, put: string];

/** แต่ละแผ่นใบมีเลขประจำตัวจากสีของมัน ใช้เลือกว่าแผ่นไหนร่วงก่อน เปลี่ยนสีก่อน */
export const LEAF_VERTEX: Swap[] = [
  ["#include <uv_pars_vertex>", "#include <uv_pars_vertex>\n varying float vCard;\n varying float vEver;"],
  [
    "#include <uv_vertex>",
    `#include <uv_vertex>
    vCard = fract( sin( dot( color, vec3( 127.1, 311.7, 74.7 ) ) ) * 4375.85 );
    // พิกัดภาพที่เลื่อนไปสองหน่วยคือใบเขียวทั้งปี
    vEver = step( 1.5, uv.x );
    vMapUv.x -= 2.0 * vEver;`,
  ],
];

/** ตัวแปรที่ส่วนระบายสีของใบต้องรู้จัก */
export const LEAF_NAMES: Swap = [
  "#include <uv_pars_fragment>",
  "#include <uv_pars_fragment>\n varying float vCard;\n varying float vEver;\n uniform vec4 airSeason;\n uniform vec2 airFoliage;\n uniform vec4 airClear;",
];

/** ทิ้งแผ่นใบที่ร่วงแล้ว และดอกหญ้าที่ตายหน้าหนาว */
export const LEAF_FALL: Swap = [
  "#include <map_fragment>",
  `
  vec2 leafCell = floor( vMapUv * 4.0 );
  // แถวแรกสามช่องคือใบไม้ผลัดใบ ช่องที่เหลือเป็นไม้คลุมดิน เฟิร์น หญ้า วัชพืช ดอก
  float leafy = step( leafCell.y, 0.5 ) * step( leafCell.x, 2.5 ) * ( 1.0 - vEver );
  float herb = ( step( leafCell.y, 0.5 ) * step( 2.5, leafCell.x ) + step( 0.5, leafCell.y ) * step( leafCell.y, 1.5 ) * step( leafCell.x, 1.5 ) + step( 1.5, leafCell.y ) * step( leafCell.y, 2.5 ) * step( leafCell.x, 1.5 ) ) * ( 1.0 - vEver );
  float flower = step( 1.5, leafCell.y ) * step( leafCell.y, 2.5 ) * step( 1.5, leafCell.x );
  float gone = leafy * ( airSeason.z * 0.30 + airSeason.w * 0.985 * airFoliage.y ) + herb * airSeason.w * 0.5 + flower * ( airSeason.w + airSeason.z * 0.5 );
  if ( vCard < gone ) discard;
  #include <map_fragment>`,
];

/** สีใบของแต่ละฤดู เปลี่ยนทีละแผ่น ไม่ใช่พร้อมกันทั้งต้น */
export const LEAF_HUES: Swap = [
  "#include <color_fragment>",
  `#include <color_fragment>
  {
    float lum = dot( diffuseColor.rgb, vec3( 0.3, 0.6, 0.1 ) );
    float pick = fract( vCard * 17.0 ), late = fract( vCard * 7.0 );
    vec3 fresh = lum * vec3( 1.35, 1.55, 0.36 );
    diffuseColor.rgb = mix( diffuseColor.rgb, fresh, airSeason.x * ( leafy * 0.65 + herb * 0.35 ) );
    // ดอกอยู่บนพุ่มสูง ต้นเล็กบนพื้นออกดอกประปราย
    float crown = mix( 0.22, 1.0, smoothstep( 1.4, 3.0, vAirPos.y ) );
    float bud = leafy * step( 1.0 - 0.52 * airFoliage.x * airSeason.x * crown, late );
    vec3 petal = mix( vec3( 0.95, 0.17, 0.38 ), vec3( 1.0, 0.56, 0.68 ), pick );
    diffuseColor.rgb = mix( diffuseColor.rgb, petal * ( 0.22 + lum * 2.4 ), bud );
    vec3 gold = pick < 0.34 ? vec3( 1.0, 0.60, 0.07 ) : ( pick < 0.70 ? vec3( 1.0, 0.31, 0.035 ) : ( pick < 0.92 ? vec3( 0.74, 0.075, 0.03 ) : vec3( 0.55, 0.62, 0.12 ) ) );
    float turned = smoothstep( late * 0.8, late * 0.8 + 0.22, airSeason.z * 1.05 );
    diffuseColor.rgb = mix( diffuseColor.rgb, gold * ( lum * 2.5 + 0.02 ), leafy * turned );
    diffuseColor.rgb = mix( diffuseColor.rgb, vec3( 0.95, 0.66, 0.26 ) * lum * 1.5, herb * airSeason.z * 0.7 * step( 0.25, pick ) );
    diffuseColor.rgb = mix( diffuseColor.rgb, vec3( 0.78, 0.52, 0.30 ) * ( lum * 1.9 + 0.015 ), ( herb * 0.85 + leafy ) * airSeason.w );
  }`,
];
