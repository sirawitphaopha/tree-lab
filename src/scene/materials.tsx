import * as THREE from "three";
import type { BarkData, MeshData } from "../engine/types";
import { FOG_FRAGMENT, NOISE, SNOW_DRIFT, type Air } from "./air";
import { LEAF_FALL, LEAF_HUES, LEAF_NAMES, LEAF_VERTEX } from "./seasons";

export function toGeometry(m: MeshData): THREE.BufferGeometry {
  const g = new THREE.BufferGeometry();
  g.setAttribute("position", new THREE.BufferAttribute(m.positions, 3));
  g.setAttribute("normal", new THREE.BufferAttribute(m.normals, 3));
  g.setAttribute("uv", new THREE.BufferAttribute(m.uvs, 2));
  g.setAttribute("color", new THREE.BufferAttribute(m.colors, 3));
  g.setIndex(new THREE.BufferAttribute(m.indices, 1));
  g.computeBoundingSphere();
  return g;
}

function picture(data: Uint8Array, width: number, srgb: boolean, repeat: boolean): THREE.DataTexture {
  const t = new THREE.DataTexture(data as Uint8Array<ArrayBuffer>, width, data.length / 4 / width, THREE.RGBAFormat);
  t.colorSpace = srgb ? THREE.SRGBColorSpace : THREE.NoColorSpace;
  t.wrapS = t.wrapT = repeat ? THREE.RepeatWrapping : THREE.ClampToEdgeWrapping;
  t.magFilter = THREE.LinearFilter;
  t.minFilter = THREE.LinearMipmapLinearFilter;
  t.generateMipmaps = true;
  t.anisotropy = 8;
  t.needsUpdate = true;
  return t;
}

type Swap = [find: string, put: string];
interface Recipe {
  kind: string;
  vertex?: Swap[];
  fragment?: Swap[];
}

const DAMP = (dark: number, shine: number): Swap[] => [
  [
    "#include <color_fragment>",
    `#include <color_fragment>\n diffuseColor.rgb *= mix( 1.0, ${dark.toFixed(2)}, airWet );`,
  ],
  [
    "#include <roughnessmap_fragment>",
    `#include <roughnessmap_fragment>\n roughnessFactor *= mix( 1.0, ${shine.toFixed(2)}, airWet );`,
  ],
];

/** หิมะเกาะด้านบนของผิว low กับ high คือทิศผิวที่เริ่มเกาะกับเกาะเต็ม patch คือสูตรให้เกาะเป็นหย่อม */
const SNOW = (low: number, high: number, patch = "1.0"): Swap => [
  "#include <normal_fragment_maps>",
  `#include <normal_fragment_maps>
  if ( airSnow > 0.001 ) {
    float upward = ( vec4( normal, 0.0 ) * viewMatrix ).y;
    float grain = airNoise( vAirPos.xz * 3.1 + vAirPos.y * 2.3 ) * 0.6 + airNoise( vAirPos.xz * 17.0 + vAirPos.y * 9.0 ) * 0.4;
    float lie = smoothstep( ${low.toFixed(2)}, ${high.toFixed(2)}, upward + 0.5 * ( grain - 0.5 ) ) * smoothstep( 0.0, 0.8, airSnow * 1.6 - grain * 0.8 ) * ( ${patch} );
    diffuseColor.rgb = mix( diffuseColor.rgb, vec3( 0.80, 0.85, 0.92 ), lie );
    metalnessFactor *= 1.0 - lie;
  }`,
];

/** ต่อวัสดุเข้ากับอากาศ หมอกสองชั้น ความเปียก ลม ฤดู หิมะ */
function airy<M extends THREE.MeshStandardMaterial>(m: M, air: Air, r: Recipe): M {
  // วัสดุแต่ละชนิดแก้เชเดอร์คนละแบบ ต้องแยกกุญแจ ไม่งั้นได้เชเดอร์ของชนิดอื่น
  m.customProgramCacheKey = () => r.kind;
  m.onBeforeCompile = (s) => {
    Object.assign(s.uniforms, {
      airTime: air.time,
      airGust: air.gust,
      airWet: air.wet,
      airRain: air.rain,
      airMist: air.mist,
      airSnow: air.snow,
      airDeep: air.deep,
      airSeason: air.season,
      airFoliage: air.foliage,
      airClear: air.clear,
      airSun: air.toSun,
      airGlow: air.glow,
    });
    const swap = (code: string, list: Swap[]) => list.reduce((c, [a, b]) => c.replace(a, () => b), code);
    s.vertexShader = swap(s.vertexShader, [
      [
        "#include <common>",
        "#include <common>\n varying vec3 vAirPos;\n uniform float airTime, airGust, airSnow, airDeep;\n" + SNOW_DRIFT,
      ],
      ...(r.vertex ?? []),
      [
        "#include <fog_vertex>",
        `#include <fog_vertex>
        vec4 airAt = vec4( transformed, 1.0 );
        #ifdef USE_INSTANCING
          airAt = instanceMatrix * airAt;
        #endif
        vAirPos = ( modelMatrix * airAt ).xyz;`,
      ],
    ]);
    s.fragmentShader = swap(s.fragmentShader, [
      [
        "#include <common>",
        `#include <common>
        varying vec3 vAirPos;
        uniform float airTime, airWet, airRain, airMist, airSnow;
        uniform vec3 airSun, airGlow;
        ${NOISE}`,
      ],
      ...(r.fragment ?? []),
      ["#include <fog_fragment>", FOG_FRAGMENT],
    ]);
  };
  return m;
}

export function barkMaterial(air: Air): THREE.MeshStandardMaterial {
  const m = new THREE.MeshStandardMaterial({ vertexColors: true, roughness: 1, metalness: 1 });
  m.name = "เปลือกไม้";
  // แผ่นผิวนูนวาดตามข้อตกลงของ glTF แกนเขียวจึงกลับด้านจากของ three.js
  m.normalScale.set(1, -1);
  return airy(m, air, {
    kind: "bark",
    // หิมะบนหลังกิ่งหนาขึ้นจริง ไม่ใช่แค่สีขาว
    vertex: [
      [
        "#include <begin_vertex>",
        "#include <begin_vertex>\n transformed.y += airSnow * 0.055 * smoothstep( 0.35, 0.85, objectNormal.y );",
      ],
    ],
    fragment: [
      SNOW(0.34, 0.72),
      // เปียกแล้วสีเข้มขึ้นอย่างเดียว ผิวยังด้าน
      ...DAMP(0.5, 0.86),
      // เปลือกไม้จริงไม่สะท้อนแดดเป็นมันตรงขอบเฉียง
      [
        "#include <lights_physical_fragment>",
        "#include <lights_physical_fragment>\n material.specularColorBlended *= mix( 0.08, 0.3, airWet ); material.specularF90 = mix( 0.02, 0.08, airWet );",
      ],
    ],
  });
}

export function dressBark(m: THREE.MeshStandardMaterial, b: BarkData) {
  for (const t of new Set([m.map, m.normalMap, m.roughnessMap])) t?.dispose();
  const surface = picture(b.surface, b.size, false, true);
  m.map = picture(b.color, b.size, true, true);
  m.normalMap = picture(b.normal, b.size, false, true);
  m.aoMap = m.roughnessMap = m.metalnessMap = surface;
  m.needsUpdate = true;
}

/** หิน เห็ด ไข่ สีมาจากจุดของตาข่าย */
export function solidMaterial(air: Air): THREE.MeshStandardMaterial {
  const m = new THREE.MeshStandardMaterial({ vertexColors: true, roughness: 0.82 });
  m.name = "หิน เห็ด ไข่";
  return airy(m, air, { kind: "solid", fragment: [...DAMP(0.6, 0.35), SNOW(0.4, 0.75)] });
}

/** ท่าของจุดผิวหนึ่งจุด ผสมจากข้อต่อสองข้อที่ Rust ฝากเลขกับน้ำหนักไว้ในพิกัดภาพ */
const FUR_POSE = /* glsl */ `
        float joints = uv.x + 0.5;
        float second = floor( joints / 64.0 );
        mat4 pose = jointPose( joints - second * 64.0 ) * ( 1.0 - uv.y ) + jointPose( second ) * uv.y;`;
const JOINT_POSE = /* glsl */ `uniform highp sampler2D poses;
      mat4 jointPose( float joint ) {
        int x = int( joint ) * 4;
        return mat4( texelFetch( poses, ivec2( x, gl_InstanceID ), 0 ), texelFetch( poses, ivec2( x + 1, gl_InstanceID ), 0 ), texelFetch( poses, ivec2( x + 2, gl_InstanceID ), 0 ), texelFetch( poses, ivec2( x + 3, gl_InstanceID ), 0 ) );
      }
      void main() {`;

/**
 * ขนสัตว์ ด้าน ขอบตัวเรืองจาง ๆ เวลาแสงส่องจากหลัง
 *
 * poses เก็บท่าของทั้งฝูง แถวละตัว ข้อต่อละสี่ช่อง ผิวแต่ละจุดผสมสองข้อตามน้ำหนักที่ Rust ฝากไว้ในพิกัดภาพ
 */
export function furMaterial(air: Air, poses: THREE.DataTexture): THREE.MeshStandardMaterial {
  const m = new THREE.MeshStandardMaterial({ vertexColors: true, roughness: 0.96 });
  m.name = "ขนสัตว์";
  const made = airy(m, air, {
    kind: "fur",
    vertex: [
      [
        "#include <beginnormal_vertex>",
        `#include <beginnormal_vertex>
        ${FUR_POSE}
        objectNormal = normalize( mat3( pose ) * objectNormal );`,
      ],
      ["#include <begin_vertex>", "vec3 transformed = ( pose * vec4( position, 1.0 ) ).xyz;"],
    ],
    fragment: [
      ...DAMP(0.72, 0.8),
      [
        "#include <lights_fragment_end>",
        `#include <lights_fragment_end>
        #if NUM_DIR_LIGHTS > 0
        {
          float rim = pow( 1.0 - saturate( dot( normal, geometryViewDir ) ), 3.0 );
          float behind = saturate( dot( - geometryViewDir, directionalLights[ 0 ].direction ) * 0.5 + 0.5 );
          reflectedLight.directDiffuse += diffuseColor.rgb * directionalLights[ 0 ].color * rim * behind * 0.22;
        }
        #endif`,
      ],
    ],
  });
  const compile = made.onBeforeCompile;
  made.onBeforeCompile = (s, r) => {
    compile.call(made, s, r);
    s.uniforms.poses = { value: poses };
    s.vertexShader = s.vertexShader.replace("void main() {", () => JOINT_POSE);
  };
  return made;
}

/** เงาของสัตว์ที่ยืดตามข้อต่อ ใช้บนแท่นวางตัวเดียว ในป่าใช้เงากลมจางแทน */
export function furShadow(poses: THREE.DataTexture): THREE.MeshDepthMaterial {
  const m = new THREE.MeshDepthMaterial({ depthPacking: THREE.RGBADepthPacking });
  m.customProgramCacheKey = () => "fur-shadow";
  m.onBeforeCompile = (s) => {
    s.uniforms.poses = { value: poses };
    s.vertexShader = s.vertexShader
      .replace("void main() {", () => JOINT_POSE)
      .replace(
        "#include <begin_vertex>",
        () => `${FUR_POSE}\n vec3 transformed = ( pose * vec4( position, 1.0 ) ).xyz;`,
      );
  };
  return m;
}

/** ดิน มีแอ่งน้ำขังตามหลุมเมื่อเปียก ฝนตกแล้วเป็นวงกระเพื่อม */
export function soilMaterial(map: THREE.Texture, air: Air): THREE.MeshStandardMaterial {
  const m = new THREE.MeshStandardMaterial({ map, vertexColors: true, roughness: 1 });
  m.name = "ดิน";
  const damp = DAMP(0.5, 0.62);
  return airy(m, air, {
    kind: "soil",
    fragment: [
      // หิมะบาง ๆ โรยบนดินก่อนผืนหิมะจะหนา
      [
        "#include <map_fragment>",
        "#include <map_fragment>\n diffuseColor.rgb = mix( diffuseColor.rgb, vec3( 0.80, 0.85, 0.92 ), airSnow * smoothstep( 0.25, 0.6, airSnow * 0.6 + airNoise( vAirPos.xz * 4.0 ) * 0.5 ) );",
      ],
      [
        "void main() {",
        `vec2 rings( vec2 p ) {
          vec2 g = vec2( 0.0 );
          for ( int k = 0; k < 2; k ++ ) {
            vec2 q = p * ( 2.4 + float( k ) * 1.9 ) + float( k ) * 13.7;
            vec2 id = floor( q );
            float h = airHash( id );
            float t = fract( airTime * 1.15 + h );
            vec2 d = fract( q ) - 0.5 - ( vec2( airHash( id + 3.1 ), airHash( id + 7.7 ) ) - 0.5 ) * 0.5;
            float l = length( d ) - t * 0.42;
            g += normalize( d + 1e-4 ) * sin( l * 52.0 ) * exp( - l * l * 210.0 ) * ( 1.0 - t );
          }
          return g;
        }
        void main() {
          float pool = smoothstep( 0.60, 0.68, airNoise( vAirPos.xz * 0.42 + 4.0 ) * 0.75 + airNoise( vAirPos.xz * 1.6 ) * 0.25 ) * smoothstep( 0.45, 0.95, airWet );`,
      ],
      damp[0]!,
      [
        "#include <roughnessmap_fragment>",
        `${damp[1]![1]}\n roughnessFactor = mix( roughnessFactor, 0.06, pool );\n diffuseColor.rgb *= mix( 1.0, 0.28, pool );`,
      ],
      [
        "#include <normal_fragment_maps>",
        `#include <normal_fragment_maps>
        {
          vec2 g = rings( vAirPos.xz ) * airRain * 0.7;
          vec3 calm = normalize( ( viewMatrix * vec4( g.x, 1.0, g.y, 0.0 ) ).xyz );
          normal = normalize( mix( normal, calm, pool ) );
        }`,
      ],
    ],
  });
}

/** ใบที่บังระหว่างกล้องกับสัตว์ที่กำลังตาม เปิดเป็นช่องให้เห็นตัว */
const PEEK: Swap = [
  "#include <clipping_planes_fragment>",
  `#include <clipping_planes_fragment>
  if ( airClear.w > 0.0 ) {
    vec3 to = airClear.xyz - cameraPosition;
    float far = length( to );
    vec3 rel = vAirPos - cameraPosition;
    float along = dot( rel, to ) / far;
    float off = length( rel - to * ( along / far ) );
    // ใบแห้งที่นอนบนพื้นไม่ได้บัง ไม่ต้องเจาะ
    float lying = step( 2.5, vMapUv.x * 4.0 ) * step( 1.0, vMapUv.y * 4.0 ) * step( vMapUv.y * 4.0, 2.0 );
    float hole = airClear.w * ( 0.5 + 0.75 * along / far ) * ( 1.0 - lying );
    if ( along < far - airClear.w * 0.08 && off < hole ) discard;
  }`,
];

const SWAY = /* glsl */ `
  #include <begin_vertex>
  {
    vec3 at = transformed;
    // ปลายแผ่นใบไหวมากกว่าโคน แผ่นภาพมีสี่แถว โคนอยู่ขอบล่างของแต่ละแถว
    float tip = 1.0 - fract( uv.y * 4.0 );
    float high = smoothstep( 0.0, 9.0, at.y );
    float puff = 0.6 + 0.4 * sin( airTime * 0.35 + at.x * 0.12 );
    float pace = 1.0 + 0.25 * airGust;
    // ขยับตามตำแหน่งในฉากอย่างเดียว เถาที่ต่อกันหลายแผ่นจึงไม่ขาดจากกัน
    vec3 slow = vec3(
      sin( airTime * 0.9 * pace + at.x * 0.45 + at.y * 0.3 ) + 0.35 * airGust,
      0.35 * sin( airTime * 1.2 * pace + at.z * 0.5 ),
      cos( airTime * 0.75 * pace + at.z * 0.4 + at.y * 0.35 ) );
    vec3 quick = vec3(
      sin( airTime * 3.1 * pace + at.y * 4.0 + at.z * 3.0 ),
      sin( airTime * 3.7 * pace + at.x * 4.0 ),
      cos( airTime * 2.9 * pace + at.x * 3.0 + at.y * 2.0 ) );
    transformed += airGust * puff * ( slow * ( 0.012 + 0.045 * high ) + quick * 0.016 * tip );
  }`;

/** ใบบาง แสงทะลุได้ ด้านหลังใบจึงเรืองเขียวเมื่อย้อนแสง */
export function leafMaterial(map: THREE.Texture, air: Air, name: string): THREE.MeshStandardMaterial {
  const m = new THREE.MeshStandardMaterial({
    map,
    vertexColors: true,
    roughness: 0.78,
    metalness: 0,
    alphaTest: 0.36,
    side: THREE.DoubleSide,
  });
  m.name = name;
  m.alphaToCoverage = true;
  return airy(m, air, {
    kind: "leaf",
    vertex: [["#include <begin_vertex>", SWAY], ...LEAF_VERTEX],
    fragment: [
      LEAF_NAMES,
      PEEK,
      LEAF_FALL,
      LEAF_HUES,
      // เกาะเป็นหย่อมตามแผ่นใบ ยังเห็นสีเขียวแทรก
      SNOW(
        0.5,
        0.95,
        "0.88 * smoothstep( 0.30, 0.62, airNoise( vMapUv * 130.0 ) * 0.7 + airNoise( vMapUv * 41.0 ) * 0.4 )",
      ),
      ...DAMP(0.8, 0.55),
      // แสงของใบมาจากทรงพุ่ม ไม่ใช่จากด้านของแผ่น จึงไม่กลับด้านแสงเมื่อเห็นหลังแผ่น
      [
        "#include <normal_fragment_begin>",
        THREE.ShaderChunk.normal_fragment_begin.replace(/gl_FrontFacing \? 1\.0 : - 1\.0/g, "1.0"),
      ],
      // ผิวใบด้าน แสงสะท้อนเฉียงของผิวมันทำให้ใบไกล ๆ ซีดเป็นสีเทา ตอนเปียกค่อยมัน
      [
        "#include <lights_physical_fragment>",
        "#include <lights_physical_fragment>\n material.specularColorBlended *= mix( 0.35, 0.8, airWet ); material.specularF90 = mix( 0.08, 0.18, airWet );",
      ],
      [
        "#include <lights_fragment_end>",
        `#include <lights_fragment_end>
        #if NUM_DIR_LIGHTS > 0
        {
          vec3 toLight = directionalLights[ 0 ].direction;
          float glow = 0.5 * pow( saturate( dot( - geometryViewDir, toLight ) ), 3.0 ) + 0.14 * saturate( 0.3 - dot( normal, toLight ) );
          reflectedLight.directDiffuse += diffuseColor.rgb * vec3( 1.0, 1.15, 0.3 ) * directionalLights[ 0 ].color * glow * RECIPROCAL_PI;
        }
        #endif`,
      ],
    ],
  });
}

/** เงาของพุ่มใบ ใบที่ร่วงแล้วต้องไม่ทอดเงา */
export function leafShadow(map: THREE.Texture, air: Air): THREE.MeshDepthMaterial {
  const m = new THREE.MeshDepthMaterial({ map, alphaTest: 0.36, side: THREE.DoubleSide });
  m.customProgramCacheKey = () => "leaf-shadow";
  m.onBeforeCompile = (s) => {
    Object.assign(s.uniforms, { airSeason: air.season, airFoliage: air.foliage });
    const swap = (code: string, list: Swap[]) => list.reduce((c, [a, b]) => c.replace(a, () => b), code);
    s.vertexShader = swap(s.vertexShader, [
      ["#include <common>", "#include <common>\n attribute vec3 color;"],
      ...LEAF_VERTEX,
    ]);
    s.fragmentShader = swap(s.fragmentShader, [LEAF_NAMES, LEAF_FALL]);
  };
  return m;
}

/** ผืนหิมะ ใช้ตาข่ายเดียวกับดินแล้วยกขึ้นตามความหนา */
export function snowMaterial(air: Air): THREE.MeshStandardMaterial {
  const m = new THREE.MeshStandardMaterial({ color: "#ffffff", roughness: 0.93 });
  m.name = "หิมะ";
  return airy(m, air, {
    kind: "snow",
    vertex: [
      [
        "#include <begin_vertex>",
        `#include <begin_vertex>
        transformed.y += airDeep * airDrift( transformed.xz ) - 0.035 * ( 1.0 - smoothstep( 0.0, 0.05, airDeep ) );`,
      ],
    ],
    fragment: [
      [
        "#include <color_fragment>",
        "#include <color_fragment>\n diffuseColor.rgb = mix( vec3( 0.56, 0.63, 0.74 ), vec3( 0.74, 0.77, 0.81 ), airNoise( vAirPos.xz * 1.3 ) );",
      ],
      [
        "#include <normal_fragment_maps>",
        `#include <normal_fragment_maps>
        {
          vec2 q = vAirPos.xz;
          float e = 0.05;
          #define HEAP( p ) ( airNoise( ( p ) * 0.9 ) * 0.30 + airNoise( ( p ) * 3.7 ) * 0.075 + airNoise( ( p ) * 13.0 ) * 0.014 )
          float h = HEAP( q );
          vec3 bump = normalize( vec3( h - HEAP( q + vec2( e, 0.0 ) ), e * 1.5, h - HEAP( q + vec2( 0.0, e ) ) ) );
          normal = normalize( normal + ( viewMatrix * vec4( bump - vec3( 0.0, 1.0, 0.0 ), 0.0 ) ).xyz );
        }`,
      ],
      [
        "#include <opaque_fragment>",
        `// เกล็ดหิมะสะท้อนแดดวิบวับ
        {
          vec2 id = floor( vAirPos.xz * 95.0 );
          float glint = step( 0.9935, airHash( id + floor( cameraPosition.xz * 9.0 ) ) ) * smoothstep( 9.0, 2.0, distance( cameraPosition, vAirPos ) );
          outgoingLight += airGlow * glint * 1.6;
        }
        #include <opaque_fragment>`,
      ],
    ],
  });
}

export function leafPicture(sheet: Uint8Array, width: number) {
  return picture(sheet, width, true, false);
}
