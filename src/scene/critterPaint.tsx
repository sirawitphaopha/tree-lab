import { FOG_FRAGMENT, NOISE } from "./air";

/** ช่องปีกบนแผ่นภาพใบ แถวล่างสุด ปีกผีเสื้อช่องสาม ปีกนกช่องสี่ */
const WING_ROW = 3;

export const WING_VERTEX = /* glsl */ `
        attribute float part;
        attribute vec3 spot, pose;
        attribute vec4 shape;
        varying vec2 vUv;
        varying vec3 vInfo;
        varying vec3 vAirPos;
        varying float vFogDepth;
        varying float vLit;
        mat3 heading( float yaw, float pitch ) {
          float c = cos( yaw ), s = sin( yaw ), p = cos( pitch ), q = sin( pitch );
          return mat3( c, 0.0, -s, s * q, p, c * q, s * p, -q, c * p );
        }
        void main() {
          float span = shape.x, chord = shape.y, kind = shape.w;
          float flap = pose.z;
          vec3 p;
          vec3 n = vec3( 0.0, 1.0, 0.0 );
          if ( part < 1.5 ) {
            // ปีกหมุนรอบแกนลำตัว โคนปีกอยู่ที่ลำตัว ด้านหน้าคือ z บวก
            float side = part;
            float out1 = position.x * span;
            p = vec3( side * out1 * cos( flap ), out1 * sin( flap ), ( position.y - 0.5 ) * chord );
            n = vec3( -side * sin( flap ), cos( flap ), 0.0 );
          } else {
            float len = kind > 2.5 ? 0.62 : ( kind > 1.5 ? 1.35 : 0.62 );
            float fat = kind > 2.5 ? 0.16 : 0.075;
            float l = ( position.y - ( kind > 1.5 && kind < 2.5 ? 0.78 : 0.5 ) ) * max( chord, span ) * len * 1.3;
            float w = ( position.x - 0.5 ) * max( chord, span ) * fat;
            p = part < 2.5 ? vec3( w, 0.0, l ) : vec3( 0.0, w, l );
          }
          mat3 r = heading( pose.x, pose.y );
          vec3 world = spot + r * p;
          vec3 wn = r * n;
          vLit = 0.55 + 0.45 * abs( wn.y );
          // ปีกแมลงปอสองคู่ใช้ลายปีกนกที่บางใส
          vUv = position.xy;
          vInfo = vec3( part, shape.z, kind );
          vAirPos = world;
          vec4 v = viewMatrix * vec4( world, 1.0 );
          vFogDepth = - v.z;
          gl_Position = projectionMatrix * v;
          if ( span < 0.001 ) gl_Position = vec4( 2.0, 2.0, 2.0, 1.0 );
        }`;

export const WING_FRAGMENT = /* glsl */ `
        uniform sampler2D sheet;
        uniform vec3 ambient, glow, fogColor, airSun, airGlow;
        uniform float fogDensity, airTime, airMist;
        varying vec2 vUv;
        varying vec3 vInfo;
        varying vec3 vAirPos;
        varying float vFogDepth;
        varying float vLit;
        ${NOISE}
        vec3 dye( float t ) {
          if ( t < 0.2 ) return vec3( 0.98, 0.52, 0.10 );
          if ( t < 0.4 ) return vec3( 0.22, 0.50, 0.95 );
          if ( t < 0.6 ) return vec3( 0.98, 0.88, 0.30 );
          if ( t < 0.8 ) return vec3( 0.95, 0.94, 0.88 );
          return vec3( 0.82, 0.26, 0.34 );
        }
        void main() {
          float part = vInfo.x, kind = vInfo.z;
          vec4 c;
          if ( part > 1.5 ) {
            float r = length( vec2( ( vUv.x - 0.5 ) * 2.0, ( vUv.y - 0.5 ) * 2.0 ) );
            if ( r > 1.0 ) discard;
            c = vec4( kind > 2.5 ? vec3( 0.10, 0.09, 0.09 ) : ( kind > 1.5 ? mix( vec3( 0.10, 0.45, 0.50 ), vec3( 0.70, 0.20, 0.10 ), step( 0.5, vInfo.y ) ) : vec3( 0.10, 0.08, 0.07 ) ), 1.0 );
          } else {
            float column = kind > 1.5 ? 3.0 : 2.0;
            vec2 q = vec2( vUv.x, 1.0 - vUv.y );
            // แมลงปอมีปีกหน้ากับปีกหลัง ใช้ภาพเดียวกันสองแถบ
            if ( kind > 1.5 && kind < 2.5 ) q.y = 0.2 + 0.5 * fract( q.y * 2.0 );
            vec2 uv = ( vec2( column, ${WING_ROW}.0 ) + clamp( q, 0.004, 0.996 ) ) / 4.0;
            c = texture2D( sheet, uv );
            if ( c.a < 0.35 ) discard;
            if ( kind < 0.5 ) c.rgb *= dye( vInfo.y );
            else if ( kind < 1.5 ) c.rgb *= vec3( 0.62, 0.50, 0.38 );
            else if ( kind < 2.5 ) c = vec4( vec3( 0.75, 0.85, 0.88 ), 0.42 );
            else c.rgb *= vec3( 0.13, 0.12, 0.13 );
          }
          vec3 light = ambient * 1.35 + glow * 1.9;
          gl_FragColor = vec4( c.rgb * light * vLit, c.a );
          #include <tonemapping_fragment>
          #include <colorspace_fragment>
          ${FOG_FRAGMENT}
        }`;

export const DOT_VERTEX = /* glsl */ `
        attribute vec3 info;
        uniform float screen, most;
        varying vec3 vInfo;
        void main() {
          vec4 v = viewMatrix * vec4( position, 1.0 );
          gl_Position = projectionMatrix * v;
          float grow = info.z > 1.5 ? 5.0 : 1.0;
          gl_PointSize = clamp( info.x * grow * screen / - v.z, info.z > 1.5 ? 5.0 : 1.3, most );
          vInfo = info;
          if ( info.x < 0.0004 ) gl_Position = vec4( 2.0, 2.0, 2.0, 1.0 );
        }`;

export const DOT_FRAGMENT = /* glsl */ `
        uniform vec3 ambient, glow;
        varying vec3 vInfo;
        void main() {
          float d = length( gl_PointCoord - 0.5 ) * 2.0;
          if ( d > 1.0 ) discard;
          if ( vInfo.z > 1.5 ) {
            // แกนสว่างจ้า รอบนอกฟุ้งเป็นแสงเขียวทอง
            float core = smoothstep( 0.22, 0.05, d );
            float halo = pow( 1.0 - d, 2.6 );
            float a = ( core + halo * 0.55 ) * vInfo.y;
            gl_FragColor = vec4( mix( vec3( 0.62, 0.95, 0.16 ), vec3( 1.0, 1.0, 0.72 ), core ), a );
          } else {
            vec3 c = vInfo.z < 0.5 ? mix( vec3( 0.85, 0.58, 0.12 ), vec3( 0.08, 0.06, 0.05 ), step( 0.5, fract( gl_PointCoord.y * 2.5 ) ) ) : vec3( 0.12, 0.11, 0.09 );
            gl_FragColor = vec4( c * ( ambient * 1.4 + glow ), smoothstep( 1.0, 0.7, d ) * 0.92 );
          }
          #include <colorspace_fragment>
        }`;
