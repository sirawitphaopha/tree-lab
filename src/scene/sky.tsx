import * as THREE from "three";
import { NOISE, type Air } from "./air";
import type { Daylight } from "./daylight";

export interface SkyMood {
  cloud: number;
  rainbow: number;
  stars: number;
  moon: number;
  flash: number;
  fog: number;
  /** ความสว่างของฟ้า ฝนหนักแล้วลดลง */
  gloom: number;
  /** หิมะบนแนวเขา */
  snow: number;
}

/** โดมท้องฟ้า ไล่สีตามเวลา ดวงอาทิตย์ ดวงจันทร์ ดาว เมฆ รุ้ง และแนวป่าไกลสุดสายตา */
export class Sky {
  readonly dome: THREE.Mesh<THREE.SphereGeometry, THREE.ShaderMaterial>;
  private room = new THREE.Scene();
  private baker: THREE.PMREMGenerator;
  private baked: THREE.WebGLRenderTarget | null = null;

  constructor(renderer: THREE.WebGLRenderer, air: Air) {
    this.baker = new THREE.PMREMGenerator(renderer);
    const c = () => ({ value: new THREE.Color() });
    const v = () => ({ value: new THREE.Vector3(0, 1, 0) });
    const n = (x = 0) => ({ value: x });
    const material = new THREE.ShaderMaterial({
      side: THREE.BackSide,
      depthWrite: false,
      fog: false,
      uniforms: {
        airTime: air.time,
        zenith: c(),
        horizon: c(),
        haze: c(),
        sunColor: c(),
        toSun: v(),
        toMoon: v(),
        sunPower: n(),
        moonPower: n(),
        night: n(),
        cloud: n(),
        rainbow: n(),
        stars: n(),
        flash: n(),
        drift: n(),
        fog: n(),
        gloom: n(1),
        snow: n(),
      },
      vertexShader: /* glsl */ `
        uniform vec3 toMoon, toSun;
        varying vec3 vDir;
        varying vec3 vClip;
        varying vec3 vMoonAt;
        varying vec3 vSunAt;
        varying vec2 vLens;
        void main() {
          vDir = position;
          mat4 turn = projectionMatrix * mat4( mat3( viewMatrix ) );
          vMoonAt = ( turn * vec4( toMoon, 1.0 ) ).xyw;
          vSunAt = ( turn * vec4( toSun, 1.0 ) ).xyw;
          vLens = 1.0 / vec2( projectionMatrix[ 0 ][ 0 ], projectionMatrix[ 1 ][ 1 ] );
          gl_Position = projectionMatrix * viewMatrix * vec4( position + cameraPosition, 1.0 );
          // อยู่ไกลสุดเสมอ วาดหลังของทึบ จุดที่โดนบังจึงไม่ต้องคำนวณฟ้า
          gl_Position.z = gl_Position.w * 0.999999;
          vClip = gl_Position.xyw;
        }`,
      fragmentShader: FRAGMENT,
    });
    this.dome = new THREE.Mesh(new THREE.SphereGeometry(140, 48, 32), material);
    this.dome.frustumCulled = false;
    this.dome.renderOrder = 3;
    const twin = new THREE.Mesh(this.dome.geometry, material);
    twin.frustumCulled = false;
    this.room.add(twin);
  }

  paint(d: Daylight, m: SkyMood, haze: THREE.Color, drift: number) {
    const u = this.dome.material.uniforms as Record<string, { value: unknown }>;
    const set = (k: string, v: number) => (u[k]!.value = v);
    (u.zenith!.value as THREE.Color).copy(d.zenith);
    (u.horizon!.value as THREE.Color).copy(d.horizon);
    (u.haze!.value as THREE.Color).copy(haze);
    (u.sunColor!.value as THREE.Color).copy(d.sun);
    (u.toSun!.value as THREE.Vector3).copy(d.toSun);
    (u.toMoon!.value as THREE.Vector3).copy(d.toMoon);
    set("sunPower", d.sunPower);
    set("moonPower", d.moonPower * m.moon);
    set("night", d.night);
    set("cloud", m.cloud);
    set("rainbow", m.rainbow * d.sunPower);
    set("stars", m.stars);
    set("flash", m.flash);
    set("drift", drift);
    set("fog", m.fog);
    set("gloom", m.gloom);
    set("snow", m.snow);
  }

  /** ภาพสะท้อนของท้องฟ้าสำหรับผิวเปียกกับแอ่งน้ำ */
  reflection(): THREE.Texture {
    const old = this.baked;
    this.baked = this.baker.fromScene(this.room, 0, 1, 200, { size: 64 });
    old?.dispose();
    return this.baked.texture;
  }

  dispose() {
    this.baked?.dispose();
    this.baker.dispose();
    this.dome.geometry.dispose();
    this.dome.material.dispose();
  }
}

const FRAGMENT = /* glsl */ `
  uniform vec3 zenith, horizon, haze, sunColor, toSun, toMoon;
  uniform float airTime, sunPower, moonPower, night, cloud, rainbow, stars, flash, drift, fog, gloom, snow;
  varying vec3 vDir, vClip, vMoonAt, vSunAt;
  varying vec2 vLens;
  ${NOISE}
  // ตำแหน่งเทียบกับดวงบนจอ เลนส์มุมกว้างยืดขอบภาพ วัดบนจอแล้วดวงกลมเสมอ
  vec2 onScreen( vec3 at ) {
    return at.z > 0.01 ? ( vClip.xy / vClip.z - at.xy / at.z ) * vLens : vec2( 9.0 );
  }
  float fbm( vec2 p ) {
    float a = 0.5, s = 0.0;
    for ( int i = 0; i < 5; i ++ ) { s += a * airNoise( p ); p = mat2( 1.6, 1.2, -1.2, 1.6 ) * p + 3.7; a *= 0.5; }
    return s;
  }
  // ดาวหนึ่งชั้น สุ่มช่องละดวง
  float starLayer( vec3 d, float scale, float rare ) {
    vec3 q = d * scale, id = floor( q ), f = fract( q ) - 0.5;
    float h = airHash( id.xy + id.z * 17.31 );
    if ( h < rare ) return 0.0;
    vec3 o = vec3( airHash( id.yz + 1.7 ), airHash( id.zx + 5.1 ), airHash( id.xy + 9.3 ) ) - 0.5;
    float blink = 0.75 + 0.25 * sin( airTime * ( 1.5 + h * 3.0 ) + h * 90.0 );
    return smoothstep( 0.16, 0.0, length( f - o * 0.6 ) ) * blink * ( h - rare ) / ( 1.0 - rare );
  }
  void main() {
    vec3 d = normalize( vDir );
    float up = max( d.y, 0.0 );
    float gray = smoothstep( 0.35, 0.95, cloud );
    vec3 top = mix( zenith, vec3( dot( mix( zenith, horizon, 0.6 ), vec3( 0.3, 0.5, 0.2 ) ) ) * vec3( 0.80, 0.86, 0.92 ), gray * 0.85 );
    vec3 low = mix( horizon, vec3( dot( horizon, vec3( 0.3, 0.5, 0.2 ) ) ) * vec3( 0.86, 0.9, 0.92 ), gray * 0.85 );
    vec3 col = mix( low, top, pow( smoothstep( 0.0, 0.72, up ), 0.62 ) ) * 1.35;

    float s = max( dot( d, toSun ), 0.0 );
    float clear = 1.0 - gray * 0.92;
    float level = smoothstep( -0.16, 0.02, toSun.y );
    col += sunColor * ( pow( s, 5.0 ) * 0.20 + pow( s, 40.0 ) * 0.5 ) * level * clear;

    // ดาวกับทางช้างเผือก
    float dark = smoothstep( 0.55, 1.0, night ) * stars * clear * smoothstep( 0.02, 0.2, d.y );
    if ( dark > 0.0 ) {
      float band = exp( - pow( dot( d, normalize( vec3( 0.55, 0.42, 0.72 ) ) ) * 3.6, 2.0 ) );
      float milk = band * ( 0.35 + 0.65 * fbm( d.xz * 5.0 + d.y * 3.0 ) );
      col += dark * ( vec3( 0.75, 0.85, 1.0 ) * ( starLayer( d, 90.0, 0.93 ) * 1.6 + starLayer( d, 170.0, 0.955 - 0.05 * band ) * 0.9 ) + vec3( 0.10, 0.12, 0.20 ) * milk * 0.8 );
    }

    // ดวงจันทร์เกือบเต็มดวง มีรอยหลุมจาง ๆ
    vec2 moonAt = onScreen( vMoonAt );
    float md = length( moonAt );
    float disc = smoothstep( 0.0285, 0.0270, md );
    vec2 face = moonAt / 0.028;
    float sea = fbm( face * 1.7 + 11.0 );
    float phase = smoothstep( -0.25, 0.35, face.x * 0.9 + 0.75 );
    vec3 moon = vec3( 1.0, 0.96, 0.86 ) * mix( 0.72, 1.5, smoothstep( 0.35, 0.6, sea ) ) * phase;
    float moonClear = 1.0 - gray * 0.8;
    col = mix( col, moon * 1.6, disc * moonPower * moonClear );
    col += vec3( 0.55, 0.68, 1.0 ) * ( exp( - md * 26.0 ) * 0.35 + exp( - md * 6.0 ) * 0.10 ) * moonPower * moonClear;

    // ดวงอาทิตย์
    float sd = length( onScreen( vSunAt ) );
    col += sunColor * ( smoothstep( 0.024, 0.019, sd ) * 22.0 + exp( - sd * 30.0 ) * 1.6 ) * level * clear;

    // รุ้งกินน้ำ อยู่ตรงข้ามดวงอาทิตย์เสมอ
    // ดวงอาทิตย์สูงเกินรุ้งจะจมใต้ขอบฟ้า ยกศูนย์กลางขึ้นให้ยังเห็นโค้ง
    vec3 anti = normalize( vec3( - toSun.x, max( - toSun.y, -0.16 ), - toSun.z ) );
    float bow = degrees( acos( clamp( dot( d, anti ), -1.0, 1.0 ) ) );
    // โค้งเล็กกว่าของจริงเล็กน้อย ให้เห็นรุ้งเป็นวงในกรอบภาพ
    float r = ( bow - 28.5 ) / 2.2;
    if ( rainbow > 0.001 && r > -0.4 && r < 1.4 ) {
      vec3 hue = clamp( vec3( 1.5 - abs( r * 4.0 - 3.6 ), 1.5 - abs( r * 4.0 - 2.1 ), 1.5 - abs( r * 4.0 - 0.7 ) ), 0.0, 1.0 );
      col += hue * smoothstep( -0.25, 0.15, r ) * smoothstep( 1.3, 0.85, r ) * rainbow * 0.62 * smoothstep( 0.0, 0.12, d.y );
    }

    // เมฆ แสงจับขอบด้านดวงอาทิตย์
    if ( d.y > 0.015 && cloud > 0.01 ) {
      vec2 q = d.xz / ( d.y + 0.16 ) * 1.05 + vec2( drift, drift * 0.35 );
      float n = fbm( q );
      float need = mix( 0.86, 0.18, cloud );
      float c = smoothstep( need, need + 0.26, n );
      float thick = smoothstep( need, need + 0.5, n );
      float lit = clamp( ( n - fbm( q + toSun.xz * 0.16 ) ) * 3.2 + 0.55, 0.0, 1.0 );
      vec3 day = mix( horizon * 0.62 + zenith * 0.2, vec3( 1.0 ) * dot( horizon, vec3( 0.4 ) ) + sunColor * 0.75 * level, lit * ( 1.0 - gray * 0.65 ) );
      vec3 shade = mix( day, day * mix( 0.72, 0.36, gray ), thick * 0.8 );
      shade += vec3( 0.25, 0.32, 0.48 ) * moonPower * lit * 0.22;
      col = mix( col, shade * 1.3, c * smoothstep( 0.015, 0.16, d.y ) );
    }
    col *= gloom;
    col += vec3( 0.62, 0.70, 1.0 ) * flash * ( 0.35 + fbm( d.xz * 3.0 ) );

    // แนวป่าไกลสุดสายตาสองชั้น
    vec2 ring = normalize( d.xz + 1e-5 );
    float back = 0.105 + 0.055 * fbm( ring * 9.0 + 2.0 ) + 0.02 * airNoise( ring * 70.0 );
    float front = 0.055 + 0.055 * fbm( ring * 13.0 + 8.0 ) + 0.022 * airNoise( ring * 110.0 );
    vec3 wood = mix( haze * vec3( 0.42, 0.52, 0.34 ), low * vec3( 0.78, 0.84, 0.92 ), snow * 0.8 );
    // พุ่มไม้เป็นก้อนรับแสงด้านบน ตีนเขาจมหมอก
    float farLeaf = airNoise( ring * 85.0 + d.y * 150.0 ) * 0.6 + airNoise( ring * 190.0 - d.y * 330.0 ) * 0.4;
    float nearLeaf = airNoise( ring * 60.0 - d.y * 110.0 ) * 0.6 + airNoise( ring * 140.0 + d.y * 260.0 ) * 0.4;
    vec3 veil = mix( haze, low * 0.8, 0.45 );
    vec3 farWood = mix( wood * ( 0.55 + 0.95 * farLeaf ), veil * 1.1, mix( 0.88, 0.58, smoothstep( 0.02, back, d.y ) ) );
    vec3 nearWood = mix( wood * ( 0.35 + 1.25 * nearLeaf ), veil, mix( 0.72, 0.26, smoothstep( -0.01, front, d.y ) ) );
    col = mix( col, farWood, smoothstep( back + 0.004, back - 0.004, d.y ) );
    col = mix( col, nearWood, smoothstep( front + 0.004, front - 0.004, d.y ) );

    gl_FragColor = vec4( col, 1.0 );
    #include <tonemapping_fragment>
    #include <colorspace_fragment>
    // หมอกลงแล้วฟ้าต่ำกับแนวเขาจมหายไปในหมอก ผสมหลังแปลงสีเหมือนหมอกของต้นไม้ สีจึงต่อกันพอดี
    float veil2 = pow( fog, 0.6 );
    gl_FragColor.rgb = mix( gl_FragColor.rgb, linearToOutputTexel( vec4( haze, 1.0 ) ).rgb, veil2 * smoothstep( mix( 0.10, 0.95, veil2 ), 0.0, d.y ) );
  }`;
