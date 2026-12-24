import * as THREE from "three";
import type { Air } from "./air";

const DROPS = 9000;
const RINGS = 1400;
const BOX = 26;

/** สายฝนรอบกล้อง เม็ดแตกบนพื้น และหยดน้ำที่ยังร่วงจากใบหลังฝนหยุด */
export class Rain {
  readonly group = new THREE.Group();
  private lines: THREE.Mesh<THREE.InstancedBufferGeometry, THREE.ShaderMaterial>;
  private splashes: THREE.Mesh<THREE.InstancedBufferGeometry, THREE.ShaderMaterial>;
  private drip = { value: 0 };

  constructor(air: Air, height: (x: number, z: number) => number) {
    this.lines = this.streaks(air);
    this.splashes = this.crowns(air);
    this.settle(height);
    this.group.add(this.lines, this.splashes);
    this.set(0, 0);
  }

  /** rain ความแรงฝน wet ความเปียก ใช้คิดหยดน้ำหลังฝน */
  set(rain: number, wet: number) {
    const drip = Math.max(0, wet - 0.25) * (1 - Math.min(1, rain * 4));
    this.drip.value = drip > 0.02 && rain < 0.02 ? 1 : 0;
    this.lines.geometry.instanceCount = rain > 0.01 ? Math.ceil(DROPS * rain) : Math.ceil(420 * drip);
    this.splashes.geometry.instanceCount = Math.ceil(RINGS * Math.min(1, rain));
    this.group.visible = rain > 0.01 || drip > 0.02;
  }

  /** ผิวดินเปลี่ยน วางเม็ดแตกใหม่ให้ตรงระดับดิน */
  settle(height: (x: number, z: number) => number) {
    const a = this.splashes.geometry.getAttribute("spot") as THREE.InstancedBufferAttribute;
    for (let i = 0; i < RINGS; i++) {
      const turn = i * 2.39996;
      const r = 1 + 22 * Math.sqrt((i + 0.5) / RINGS);
      const [x, z] = [Math.cos(turn) * r, Math.sin(turn) * r];
      a.setXYZW(i, x, height(x, z) + 0.012, z, (i * 0.61803) % 1);
    }
    a.needsUpdate = true;
  }

  private streaks(air: Air) {
    const g = new THREE.InstancedBufferGeometry();
    g.index = new THREE.BufferAttribute(new Uint16Array([0, 1, 2, 1, 3, 2]), 1);
    g.setAttribute("position", new THREE.BufferAttribute(new Float32Array([-1, 0, 0, 1, 0, 0, -1, 1, 0, 1, 1, 0]), 3));
    const seed = new Float32Array(DROPS * 4);
    for (let i = 0; i < seed.length; i++) seed[i] = Math.random();
    g.setAttribute("seed", new THREE.InstancedBufferAttribute(seed, 4));
    const m = new THREE.ShaderMaterial({
      uniforms: { airTime: air.time, airGust: air.gust, ambient: air.ambient, drip: this.drip },
      transparent: true,
      side: THREE.DoubleSide,
      depthWrite: false,
      vertexShader: /* glsl */ `
        attribute vec4 seed;
        uniform float airTime, airGust, drip;
        varying float vAlong;
        varying float vFade;
        void main() {
          float speed = mix( 11.0 + seed.w * 4.0, 5.0 + seed.w * 2.0, drip );
          vec3 fall = normalize( vec3( 0.075 * airGust * ( 1.0 - drip ), -1.0, 0.03 * airGust * ( 1.0 - drip ) ) );
          vec3 box = mix( vec3( ${BOX}.0, 17.0, ${BOX}.0 ), vec3( 18.0, 11.0, 18.0 ), drip );
          vec3 centre = mix( cameraPosition, vec3( 0.0, 5.5, 0.0 ), drip );
          vec3 p = seed.xyz * box + fall * speed * airTime;
          p = mod( p - centre + box * 0.5, box ) - box * 0.5 + centre;
          float len = mix( 0.42 + 0.35 * seed.w, 0.07, drip );
          vec3 side = normalize( cross( fall, cameraPosition - p ) );
          float away = distance( cameraPosition, p );
          float wide = mix( 0.0034, 0.005, drip ) + away * 0.0005;
          vec3 q = p + side * position.x * wide - fall * position.y * len;
          vAlong = position.y;
          // ใต้พุ่มฝนบางกว่าในที่โล่ง
          float roof = 1.0 - 0.72 * smoothstep( 9.5, 5.0, length( p.xz ) ) * smoothstep( 11.0, 8.0, p.y ) * ( 1.0 - drip );
          vFade = smoothstep( 0.5, 2.2, away ) * smoothstep( 13.5, 9.0, away * ( 1.0 - drip * 0.7 ) ) * step( 0.05, p.y ) * step( seed.w, roof );
          gl_Position = projectionMatrix * viewMatrix * vec4( q, 1.0 );
        }`,
      fragmentShader: /* glsl */ `
        uniform vec3 ambient;
        uniform float drip;
        varying float vAlong;
        varying float vFade;
        void main() {
          float a = smoothstep( 0.0, 0.25, vAlong ) * smoothstep( 1.0, 0.5, vAlong ) * vFade * mix( 0.62, 0.75, drip );
          if ( a < 0.004 ) discard;
          gl_FragColor = vec4( ambient * vec3( 1.15, 1.28, 1.42 ) + 0.10, a );
          #include <tonemapping_fragment>
          #include <colorspace_fragment>
        }`,
    });
    const mesh = new THREE.Mesh(g, m);
    mesh.frustumCulled = false;
    mesh.renderOrder = 7;
    return mesh;
  }

  private crowns(air: Air) {
    const g = new THREE.InstancedBufferGeometry();
    g.index = new THREE.BufferAttribute(new Uint16Array([0, 1, 2, 1, 3, 2]), 1);
    g.setAttribute(
      "position",
      new THREE.BufferAttribute(new Float32Array([-1, 0, 1, 1, 0, 1, -1, 0, -1, 1, 0, -1]), 3),
    );
    g.setAttribute("spot", new THREE.InstancedBufferAttribute(new Float32Array(RINGS * 4), 4));
    const m = new THREE.ShaderMaterial({
      uniforms: { airTime: air.time, ambient: air.ambient },
      transparent: true,
      side: THREE.DoubleSide,
      depthWrite: false,
      polygonOffset: true,
      polygonOffsetFactor: -2,
      vertexShader: /* glsl */ `
        attribute vec4 spot;
        uniform float airTime;
        varying vec2 vAt;
        varying float vAge;
        void main() {
          float beat = airTime * ( 1.6 + spot.w ) + spot.w * 40.0;
          vAge = fract( beat );
          float turn = floor( beat ) * 2.4 + spot.w * 6.28;
          vec3 p = spot.xyz + vec3( cos( turn ), 0.0, sin( turn ) ) * 0.35;
          vAt = position.xz;
          gl_Position = projectionMatrix * viewMatrix * vec4( p + position * mix( 0.015, 0.085, vAge ), 1.0 );
        }`,
      fragmentShader: /* glsl */ `
        uniform vec3 ambient;
        varying vec2 vAt;
        varying float vAge;
        void main() {
          float r = length( vAt );
          float a = smoothstep( 0.62, 0.86, r ) * smoothstep( 1.0, 0.9, r ) * ( 1.0 - vAge ) * 0.55;
          if ( a < 0.01 ) discard;
          gl_FragColor = vec4( ambient * 1.05 + 0.04, a );
          #include <tonemapping_fragment>
          #include <colorspace_fragment>
        }`,
    });
    const mesh = new THREE.Mesh(g, m);
    mesh.frustumCulled = false;
    mesh.renderOrder = 6;
    return mesh;
  }
}
