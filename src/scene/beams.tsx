import * as THREE from "three";

const RAYS = 26;

/** ลำแสงที่ลอดพุ่มใบ กลางวันสีแดด กลางคืนเป็นแสงจันทร์จาง ๆ */
export class Beams {
  readonly group = new THREE.Group();
  private light = { value: new THREE.Vector3(0, 1, 0) };
  private power = { value: 1 };
  private tint = { value: new THREE.Color(1, 0.86, 0.52) };

  constructor(private time: { value: number }) {
    this.group.add(this.rays());
  }

  aim(toSun: THREE.Vector3, power: number, tint: THREE.Color) {
    this.tint.value.copy(tint);
    this.light.value.copy(toSun);
    this.power.value = power;
    this.group.visible = power > 0.01;
  }

  /** แต่ละลำเป็นแผ่นบางที่หันหากล้องเสมอ ยาวตามทิศแดด */
  private rays() {
    const g = new THREE.InstancedBufferGeometry();
    g.index = new THREE.BufferAttribute(new Uint16Array([0, 1, 2, 1, 3, 2]), 1);
    g.setAttribute("position", new THREE.BufferAttribute(new Float32Array([-1, 0, 0, 1, 0, 0, -1, 1, 0, 1, 1, 0]), 3));
    const spot = new Float32Array(RAYS * 4);
    for (let i = 0; i < RAYS; i++) {
      // ปลายลำแสงตกรอบโคนต้น กว้างแคบสลับกัน
      const a = i * 2.4;
      const r = 1 + 6.5 * Math.sqrt((i + 0.5) / RAYS);
      spot.set([Math.cos(a) * r, Math.sin(a) * r, 0.22 + 0.5 * ((i * 0.618) % 1), (i * 0.377) % 1], i * 4);
    }
    g.setAttribute("spot", new THREE.InstancedBufferAttribute(spot, 4));
    g.instanceCount = RAYS;
    const m = new THREE.ShaderMaterial({
      uniforms: { toSun: this.light, power: this.power, time: this.time, tint: this.tint },
      transparent: true,
      depthWrite: false,
      side: THREE.DoubleSide,
      blending: THREE.AdditiveBlending,
      vertexShader: /* glsl */ `
        attribute vec4 spot;
        uniform vec3 toSun;
        varying vec2 at;
        varying float seed;
        void main() {
          vec3 foot = vec3( spot.x, 0.1, spot.y );
          vec3 mid = foot + toSun * 8.0;
          vec3 side = normalize( cross( toSun, cameraPosition - mid ) );
          vec3 p = foot + toSun * ( position.y * 17.0 ) + side * position.x * spot.z * ( 1.25 - 0.4 * position.y );
          at = position.xy;
          seed = spot.w;
          gl_Position = projectionMatrix * viewMatrix * vec4( p, 1.0 );
        }`,
      fragmentShader: /* glsl */ `
        uniform float power;
        uniform float time;
        uniform vec3 tint;
        varying vec2 at;
        varying float seed;
        void main() {
          float edge = pow( 1.0 - abs( at.x ), 2.0 );
          float strands = 0.7 + 0.3 * sin( at.x * 9.0 + seed * 40.0 );
          float ends = smoothstep( 0.0, 0.3, at.y ) * smoothstep( 1.0, 0.55, at.y );
          float breath = 0.75 + 0.25 * sin( time * 0.25 + seed * 30.0 );
          gl_FragColor = vec4( tint, edge * strands * ends * breath * 0.26 * power );
        }`,
    });
    const mesh = new THREE.Mesh(g, m);
    mesh.frustumCulled = false;
    mesh.renderOrder = 5;
    return mesh;
  }
}
