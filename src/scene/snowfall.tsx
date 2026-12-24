import * as THREE from "three";
import type { Air } from "./air";

const FLAKES = 16000;

/** เกล็ดหิมะลอยลงรอบกล้อง ส่ายตามลม */
export class Snowfall {
  readonly points: THREE.Points<THREE.BufferGeometry, THREE.ShaderMaterial>;

  constructor(air: Air) {
    const g = new THREE.BufferGeometry();
    const p = new Float32Array(FLAKES * 3);
    for (let i = 0; i < p.length; i++) p[i] = Math.random();
    g.setAttribute("position", new THREE.BufferAttribute(p, 3));
    const m = new THREE.ShaderMaterial({
      uniforms: { airTime: air.time, airGust: air.gust, ambient: air.ambient, glow: air.glow, screen: { value: 1000 } },
      transparent: true,
      depthWrite: false,
      vertexShader: /* glsl */ `
        uniform float airTime, airGust, screen;
        varying float vShow;
        void main() {
          float id = fract( position.x * 91.7 + position.y * 37.3 );
          vec3 box = vec3( 30.0, 17.0, 30.0 );
          float t = airTime;
          vec3 p = position * box;
          p.y -= t * ( 0.75 + 0.75 * id );
          p.x += t * 0.55 * airGust + 0.35 * sin( t * ( 0.6 + id ) + id * 40.0 );
          p.z += t * 0.22 * airGust + 0.35 * cos( t * ( 0.5 + id * 0.7 ) + id * 70.0 );
          p = mod( p - cameraPosition + box * 0.5, box ) - box * 0.5 + cameraPosition;
          vec4 v = viewMatrix * vec4( p, 1.0 );
          gl_Position = projectionMatrix * v;
          gl_PointSize = clamp( ( 0.014 + 0.020 * id ) * screen / - v.z, 1.2, 22.0 );
          vShow = smoothstep( 0.4, 1.4, - v.z ) * smoothstep( 15.0, 10.0, length( p - cameraPosition ) );
        }`,
      fragmentShader: /* glsl */ `
        uniform vec3 ambient, glow;
        varying float vShow;
        void main() {
          float d = length( gl_PointCoord - 0.5 ) * 2.0;
          float a = smoothstep( 1.0, 0.25, d ) * vShow * 0.92;
          if ( a < 0.01 ) discard;
          gl_FragColor = vec4( ambient * 1.9 + glow * 0.8 + 0.06, a );
          #include <tonemapping_fragment>
          #include <colorspace_fragment>
        }`,
    });
    this.points = new THREE.Points(g, m);
    this.points.frustumCulled = false;
    this.points.renderOrder = 7;
    this.points.visible = false;
  }

  set(snow: number) {
    this.points.visible = snow > 0.01;
    this.points.geometry.setDrawRange(0, Math.ceil(FLAKES * Math.min(1, snow)));
  }

  setScreen(pixels: number, fov: number) {
    this.points.material.uniforms.screen!.value = pixels / (2 * Math.tan((fov * Math.PI) / 360));
  }
}
