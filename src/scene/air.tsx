import * as THREE from "three";
import type { Look } from "./look";
import { weighSeasons } from "./seasons";
import type { Climate } from "./weather";

/** แถบหิมะทับถม 1 หนากี่เมตร */
const HEAP_M = 0.46;

/** สภาพอากาศที่วัสดุทุกชิ้นอ่านร่วมกัน เปลี่ยนที่เดียวทั้งฉากเปลี่ยนตาม */
export interface Air {
  time: { value: number };
  /** แรงลม 0 คือนิ่ง */
  gust: { value: number };
  /** ความเปียกของผิว 0 ถึง 1 */
  wet: { value: number };
  rain: { value: number };
  /** น้ำหนักของสี่ฤดู ใบไม้ผลิ ร้อน ใบไม้ร่วง หนาว รวมกันได้หนึ่ง */
  season: { value: THREE.Vector4 };
  /** ปริมาณดอกตอนใบไม้ผลิ กับใบที่ร่วงตอนหนาว */
  foliage: { value: THREE.Vector2 };
  /** หิมะเกาะผิวที่หันขึ้น 0 ถึง 1 */
  snow: { value: number };
  /** หิมะบนพื้นหนากี่เมตร */
  deep: { value: number };
  /** ตัวที่กล้องตามอยู่ กับรัศมีที่ต้องเปิดให้เห็น ศูนย์คือไม่ได้ตามใคร */
  clear: { value: THREE.Vector4 };
  /** หมอกเตี้ยเลียดดิน */
  mist: { value: number };
  toSun: { value: THREE.Vector3 };
  /** สีแสงที่หมอกรับจากดวงอาทิตย์ */
  glow: { value: THREE.Color };
  /** แสงรวมที่ตกบนของชิ้นเล็กที่ไม่ได้คิดแสงเต็มรูปแบบ */
  ambient: { value: THREE.Color };
}

export function newAir(): Air {
  return {
    time: { value: 0 },
    gust: { value: 1 },
    wet: { value: 0 },
    rain: { value: 0 },
    season: { value: new THREE.Vector4(0, 1, 0, 0) },
    foliage: { value: new THREE.Vector2(1, 1) },
    snow: { value: 0 },
    deep: { value: 0 },
    clear: { value: new THREE.Vector4(0, 0, 0, 0) },
    mist: { value: 0 },
    toSun: { value: new THREE.Vector3(0, 1, 0) },
    glow: { value: new THREE.Color(0, 0, 0) },
    ambient: { value: new THREE.Color(1, 1, 1) },
  };
}

export const NOISE = /* glsl */ `
  float airHash( vec2 p ) {
    vec3 q = fract( vec3( p.xyx ) * 0.1031 );
    q += dot( q, q.yzx + 33.33 );
    return fract( ( q.x + q.y ) * q.z );
  }
  float airNoise( vec2 p ) {
    vec2 i = floor( p ), f = fract( p );
    f = f * f * ( 3.0 - 2.0 * f );
    return mix( mix( airHash( i ), airHash( i + vec2( 1, 0 ) ), f.x ), mix( airHash( i + vec2( 0, 1 ) ), airHash( i + vec2( 1, 1 ) ), f.x ), f.y );
  }`;

/** หมอกสองชั้น ชั้นไกลจางตามระยะ ชั้นเตี้ยหนาใกล้ดิน และเรืองเมื่อมองไปทางดวงอาทิตย์ */
export const FOG_FRAGMENT = /* glsl */ `
  #ifdef USE_FOG
  {
    float far = 1.0 - exp( - fogDensity * fogDensity * vFogDepth * vFogDepth );
    float drift = 0.55 + 0.45 * airNoise( vAirPos.xz * 0.16 + vec2( airTime * 0.05, airTime * 0.02 ) );
    float low = airMist * drift * exp( - max( vAirPos.y - 0.2, 0.0 ) * 0.62 ) * ( 1.0 - exp( - vFogDepth * 0.085 ) );
    float sunny = pow( max( dot( normalize( vAirPos - cameraPosition ), airSun ), 0.0 ), 6.0 );
    vec3 haze = fogColor + airGlow * sunny * 0.6;
    vec3 white = mix( fogColor, vec3( dot( fogColor, vec3( 0.333 ) ) * 1.9 ), 0.6 ) + airGlow * ( 0.12 + sunny * 0.5 );
    gl_FragColor.rgb = mix( gl_FragColor.rgb, haze, far );
    gl_FragColor.rgb = mix( gl_FragColor.rgb, white, clamp( low, 0.0, 0.94 ) );
  }
  #endif`;

/** หิมะหนาบางตามพื้นที่ สูตรเดียวกับ terrain::drift ฝั่ง Rust สัตว์จึงเดินบนผิวหิมะพอดี */
export const SNOW_DRIFT = /* glsl */ `
  float airDrift( vec2 p ) {
    float wave = sin( p.x * 0.9 ) * sin( p.y * 1.1 ) * 0.14 + sin( p.x * 0.31 + p.y * 0.23 ) * 0.10;
    return ( 0.86 + wave ) * mix( 0.35, 1.0, smoothstep( 0.9, 3.0, length( p ) ) );
  }`;

/** ส่งอากาศและฤดูของจังหวะนี้ให้วัสดุทุกชิ้น ในสตูดิโอไม่มีฝนกับหิมะ */
export function breathe(a: Air, l: Look, n: Climate, dt: number) {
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
}

/** หิมะตรงจุดนี้หนาเป็นกี่เท่า สูตรเดียวกับ airDrift ข้างบนและ terrain::drift */
export function heapShape(x: number, z: number) {
  const wave = Math.sin(x * 0.9) * Math.sin(z * 1.1) * 0.14 + Math.sin(x * 0.31 + z * 0.23) * 0.1;
  return (0.86 + wave) * (0.35 + 0.65 * THREE.MathUtils.smoothstep(Math.hypot(x, z), 0.9, 3));
}
