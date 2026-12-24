import * as THREE from "three";
import type { Air } from "./air";

/** แถบปรับได้ถึงสองเท่า จึงเตรียมจำนวนไว้สองเท่าของค่าตั้งต้น */
const MOTES = 3600;
const CHIPS = 2200;
const FALLING = 1100;
/** ฤดูร้อนใบร่วงประปราย ใบไม้ร่วงกับใบไม้ผลิปลิวเยอะขึ้น */
const CALM_FALL = 130;

export interface DriftAmount {
  dust: number;
  chips: number;
  falling: number;
}

/** ของที่ลอยในอากาศ ละอองเรืองแดด เศษเปลือกกับเศษใบปลิว และใบไม้ที่ร่วงหมุนลงมา */
export class Drift {
  readonly group = new THREE.Group();
  private motes: THREE.Points<THREE.BufferGeometry, THREE.ShaderMaterial>;
  private chips: THREE.Mesh<THREE.InstancedBufferGeometry, THREE.ShaderMaterial>;
  private falling: THREE.Mesh<THREE.InstancedBufferGeometry, THREE.ShaderMaterial>;
  /** ฝนตกละอองหาย */
  private dry = { value: 1 };
  private shine = { value: 1 };

  constructor(air: Air) {
    this.motes = this.makeMotes(air);
    this.chips = this.makeQuads(air, CHIPS, "chip");
    this.falling = this.makeQuads(air, FALLING, "leaf");
    this.group.add(this.motes, this.chips, this.falling);
  }

  /** season คือน้ำหนักสี่ฤดู ใบไม้ผลิ ร้อน ใบไม้ร่วง หนาว */
  set(a: DriftAmount, rain: number, shine: number, season: THREE.Vector4) {
    const often = 1 + 3.2 * season.z + 1.8 * season.x - 0.9 * season.w;
    this.dry.value = 1 - Math.min(1, rain * 2);
    this.shine.value = shine;
    this.motes.geometry.setDrawRange(0, Math.round((MOTES / 2) * a.dust));
    this.chips.geometry.instanceCount = Math.round((CHIPS / 2) * a.chips);
    this.falling.geometry.instanceCount = Math.min(FALLING, Math.round(CALM_FALL * a.falling * often));
    this.dry.value *= 1 - 0.8 * season.w;
    this.motes.visible = a.dust > 0.01 && this.dry.value > 0.02;
    this.chips.visible = a.chips > 0.01 && this.dry.value > 0.02;
    this.falling.visible = a.falling > 0.01;
  }

  private makeMotes(air: Air) {
    const p = new Float32Array(MOTES * 3);
    for (let i = 0; i < MOTES; i++) {
      // กระจายสลับลำดับ ลดจำนวนแล้วยังทั่วทั้งลาน
      const k = (i * 1597) % MOTES;
      const a = k * 2.39996;
      const r = 1.2 + 15 * Math.sqrt((k + 0.5) / MOTES);
      p.set([Math.cos(a) * r, 0.2 + 10 * ((k * 0.7548) % 1), Math.sin(a) * r], i * 3);
    }
    const g = new THREE.BufferGeometry();
    g.setAttribute("position", new THREE.BufferAttribute(p, 3));
    const m = new THREE.ShaderMaterial({
      uniforms: { airTime: air.time, airGust: air.gust, glow: air.glow, dry: this.dry, shine: this.shine },
      transparent: true,
      depthWrite: false,
      blending: THREE.AdditiveBlending,
      vertexShader: /* glsl */ `
        uniform float airTime, airGust;
        varying float vGlow;
        void main() {
          float id = position.x * 12.9 + position.z * 7.3;
          float t = airTime * ( 0.6 + 0.4 * airGust );
          vec3 p = position + 0.65 * vec3( sin( t * 0.21 + id ), sin( t * 0.17 + id * 1.7 ), cos( t * 0.19 + id * 0.6 ) );
          p.x += mod( t * 0.10 * airGust + id, 2.0 ) - 1.0;
          vGlow = pow( 0.5 + 0.5 * sin( t * 0.6 + id * 3.0 ), 2.4 );
          vec4 v = viewMatrix * vec4( p, 1.0 );
          gl_Position = projectionMatrix * v;
          gl_PointSize = clamp( ( 22.0 + 20.0 * fract( id * 3.7 ) ) / - v.z, 1.0, 8.0 );
          vGlow *= smoothstep( 0.35, 1.2, - v.z );
        }`,
      fragmentShader: /* glsl */ `
        uniform vec3 glow;
        uniform float dry, shine;
        varying float vGlow;
        void main() {
          float d = length( gl_PointCoord - 0.5 ) * 2.0;
          gl_FragColor = vec4( glow * 1.2 + 0.05, smoothstep( 1.0, 0.0, d ) * vGlow * 0.62 * dry * shine );
        }`,
    });
    const points = new THREE.Points(g, m);
    points.frustumCulled = false;
    points.renderOrder = 6;
    return points;
  }

  /** แผ่นเล็กที่พลิกไปมา เศษปลิวตามลม ส่วนใบร่วงวนลงพื้นแล้วเริ่มใหม่ข้างบน */
  private makeQuads(air: Air, count: number, kind: "chip" | "leaf") {
    const g = new THREE.InstancedBufferGeometry();
    g.index = new THREE.BufferAttribute(new Uint16Array([0, 1, 2, 1, 3, 2]), 1);
    g.setAttribute(
      "position",
      new THREE.BufferAttribute(new Float32Array([-1, -1, 0, 1, -1, 0, -1, 1, 0, 1, 1, 0]), 3),
    );
    const seed = new Float32Array(count * 4);
    for (let i = 0; i < seed.length; i++) seed[i] = Math.random();
    g.setAttribute("seed", new THREE.InstancedBufferAttribute(seed, 4));
    const path =
      kind === "chip"
        ? `vec3 box = vec3( 28.0, 9.0, 28.0 );
           vec3 p = seed.xyz * box + vec3( 0.32 * airGust, -0.10 - 0.12 * seed.w, 0.10 * airGust ) * airTime;
           p += 0.4 * vec3( sin( airTime * 0.7 + seed.w * 40.0 ), sin( airTime * 0.9 + seed.x * 40.0 ), cos( airTime * 0.6 + seed.y * 40.0 ) );
           p = mod( p, box ) - vec3( 14.0, -0.12, 14.0 );
           float size = 0.0035 + 0.0085 * seed.w * seed.w;
           float spin = airTime * ( 1.0 + 3.0 * seed.x ) * ( 0.5 + 0.5 * airGust );
           vShow = smoothstep( 0.0, 0.5, p.y ) * smoothstep( 9.0, 7.5, p.y );`
        : `float life = fract( airTime * ( 0.055 + 0.04 * seed.w ) * ( 0.75 + 0.25 * airGust ) + seed.z * 7.0 );
           float turn = seed.x * 6.283;
           float r = 0.8 + 9.0 * sqrt( seed.y );
           float top = 7.0 + 6.5 * seed.w;
           vec3 p = vec3( cos( turn ) * r, top * ( 1.0 - life ) + 0.03, sin( turn ) * r );
           float swing = airTime * ( 1.3 + seed.x ) + seed.w * 30.0;
           p += vec3( sin( swing ), 0.12 * sin( swing * 2.0 ), cos( swing * 0.8 ) ) * 0.42 * smoothstep( 0.0, 0.1, 1.0 - life );
           p.x += 1.6 * airGust * life;
           float size = 0.034 + 0.026 * seed.z;
           float spin = swing * 1.5 * smoothstep( 0.0, 0.06, 1.0 - life );
           vShow = smoothstep( 0.0, 0.05, life ) * smoothstep( 1.0, 0.96, life );`;
    const shape =
      kind === "chip"
        ? `float edge = 0.62 + 0.3 * sin( atan( vAt.y, vAt.x ) * 3.0 + vSeed.x * 20.0 ) * vSeed.y;
           if ( length( vAt ) > edge ) discard;
           vec3 c = mix( vec3( 0.42, 0.30, 0.17 ), vec3( 0.52, 0.56, 0.24 ), step( 0.55, vSeed.z ) ) * ( 0.7 + 0.6 * vSeed.w );`
        : `float along = vAt.y * 0.5 + 0.5;
           float wide = 0.62 * pow( max( sin( pow( along, 0.85 ) * 3.14159 ), 0.0 ), 0.8 );
           if ( abs( vAt.x ) > wide ) discard;
           vec3 c = mix( vec3( 0.40, 0.46, 0.13 ), mix( vec3( 0.62, 0.40, 0.14 ), vec3( 0.72, 0.58, 0.22 ), vSeed.w ), step( 0.35, vSeed.y ) );
           c *= 0.8 + 0.3 * step( 0.0, vAt.x );
           c = mix( c, c * 1.5, smoothstep( 0.07, 0.02, abs( vAt.x ) ) );
           vec3 fall = vSeed.y < 0.4 ? vec3( 0.95, 0.52, 0.06 ) : ( vSeed.y < 0.75 ? vec3( 0.92, 0.27, 0.04 ) : vec3( 0.66, 0.07, 0.03 ) );
           c = mix( c, fall, airSeason.z );
           // ใบไม้ผลิเป็นกลีบดอกเล็ก ๆ
           if ( airSeason.x > vSeed.x * 0.98 + 0.01 ) { if ( length( vAt - vec2( 0.0, -0.45 ) ) > 0.5 ) discard; c = mix( vec3( 0.95, 0.50, 0.62 ), vec3( 1.0, 0.86, 0.89 ), vSeed.w ); }`;
    const m = new THREE.ShaderMaterial({
      uniforms: {
        airTime: air.time,
        airGust: air.gust,
        ambient: air.ambient,
        glow: air.glow,
        dry: this.dry,
        airSeason: air.season,
      },
      side: THREE.DoubleSide,
      transparent: true,
      vertexShader: /* glsl */ `
        attribute vec4 seed;
        uniform float airTime, airGust;
        varying vec2 vAt;
        varying vec4 vSeed;
        varying float vShow;
        varying float vLit;
        void main() {
          ${path}
          vec3 axis = normalize( vec3( seed.x - 0.5, seed.y * 0.6 + 0.2, seed.z - 0.5 ) );
          vec3 a = normalize( cross( axis, vec3( 0.31, 0.2, 0.93 ) ) );
          vec3 b = cross( axis, a );
          vec3 u = a * cos( spin ) + b * sin( spin );
          vec3 w = normalize( mix( axis, b * cos( spin ) - a * sin( spin ), 0.5 + 0.5 * sin( spin * 0.7 ) ) );
          vec3 q = p + ( u * position.x + w * position.y ) * size;
          vAt = position.xy;
          vSeed = seed;
          vLit = 0.45 + 0.55 * abs( normalize( cross( u, w ) ).y );
          vShow *= smoothstep( 0.3, 0.9, distance( cameraPosition, p ) );
          gl_Position = projectionMatrix * viewMatrix * vec4( q, 1.0 );
        }`,
      fragmentShader: /* glsl */ `
        uniform vec3 ambient, glow;
        uniform float dry;
        uniform vec4 airSeason;
        varying vec2 vAt;
        varying vec4 vSeed;
        varying float vShow;
        varying float vLit;
        void main() {
          ${shape}
          gl_FragColor = vec4( c * ( ambient * 1.3 + glow * 1.7 ) * vLit, vShow * ${kind === "chip" ? "dry" : "1.0"} );
          #include <tonemapping_fragment>
          #include <colorspace_fragment>
        }`,
    });
    const mesh = new THREE.Mesh(g, m);
    mesh.frustumCulled = false;
    mesh.renderOrder = 4;
    return mesh;
  }
}
