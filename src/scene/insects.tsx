import * as THREE from "three";
import { habitOf, insectPose, type InsectPose } from "./insectPose";
import type { Model } from "./models";

const opened = new Map<string, Promise<THREE.Group>>();

function load(file: string): Promise<THREE.Group> {
  let job = opened.get(file);
  if (!job) {
    job = import("three/examples/jsm/loaders/GLTFLoader.js").then(async ({ GLTFLoader }) => {
      const { scene } = await new GLTFLoader().loadAsync(`${import.meta.env.BASE_URL}models/${file}`);
      scene.traverse((o) => {
        if (!(o instanceof THREE.Mesh)) return;
        o.castShadow = o.receiveShadow = true;
        // ปีกพับแล้วกล่องครอบเดิมใช้ไม่ได้
        o.frustumCulled = false;
        if (!/^(fore|hind)/.test(o.name)) return;
        const skin = o.material as THREE.MeshStandardMaterial;
        shimmer(skin);
        // ปีกแก้ว เงาทอดเฉพาะส่วนที่มีเกล็ด
        if (skin.transparent) {
          o.customDepthMaterial = new THREE.MeshDepthMaterial({
            depthPacking: THREE.RGBADepthPacking,
            map: skin.map,
            alphaTest: 0.5,
          });
        }
      });
      return scene;
    });
    // โหลดไม่สำเร็จ ครั้งหน้าลองใหม่ได้
    job.catch(() => opened.delete(file));
    opened.set(file, job);
  }
  return job;
}

/** แมลงจากไฟล์ .glb ปีกสี่ข้างหมุนที่โคนปีก */
export async function openInsect(file: string): Promise<Model> {
  const group = (await load(file)).clone(true);
  const habit = habitOf(file);
  const body = group.getObjectByName("body")!;
  const [perched, tucked] = [group.getObjectByName("legs"), group.getObjectByName("legs-up")];
  const wings: { wing: THREE.Object3D; side: number; hind: boolean; root: number }[] = [];
  let triangles = 0;
  group.traverse((o) => {
    if (o instanceof THREE.Mesh && o !== tucked) triangles += (o.geometry.index?.count ?? 0) / 3;
    const [, pair, side] = /^(fore|hind)-([LR])/.exec(o.name) ?? [];
    if (!pair) return;
    // ลู่ปีกในระนาบปีกก่อน แล้วค่อยยกขึ้นลง
    o.rotation.order = "ZYX";
    wings.push({ wing: o, side: side === "L" ? 1 : -1, hind: pair === "hind", root: o.position.x });
  });
  const place = (p: InsectPose) => {
    for (const w of wings) {
      const [lift, sweep] = w.hind ? p.hind : p.fore;
      w.wing.rotation.set(0, w.side * sweep, w.side * lift);
      if (w.hind) w.wing.position.x = w.root + w.side * p.gap;
    }
    body.rotation.x = -p.pitch;
    body.position.y = p.rise * body.scale.x;
    if (perched) perched.visible = !p.aloft;
    if (tucked) tucked.visible = p.aloft;
  };
  const pose = (clock: number, act: number) => place(insectPose(habit, clock, act));
  pose(0, 0);
  return {
    group,
    base: null,
    box: new THREE.Box3().setFromObject(group),
    triangles,
    grounded: false,
    move: pose,
    forFile: () => {
      const copy = group.clone(true);
      // ไฟล์ที่บันทึกเป็นท่ากางปีกราบ ขายืน
      copy.traverse((o) => /^(fore|hind)/.test(o.name) && o.rotation.set(0, 0, 0));
      for (const w of wings) copy.getObjectByName(w.wing.name)?.position.setX(w.root);
      const rest = copy.getObjectByName("body");
      rest?.position.setY(0);
      rest?.rotation.set(0, 0, 0);
      copy.getObjectByName("legs-up")?.removeFromParent();
      const legs = copy.getObjectByName("legs");
      if (legs) legs.visible = true;
      return copy;
    },
    dispose: () => {},
  };
}

/** เกล็ดปีกสีน้ำเงินกับเขียวเหลือบตามมุมมอง น้ำเงินมองเฉียงออกม่วง ส่วนสีอื่นด้านตามเดิม */
function shimmer(m: THREE.MeshStandardMaterial) {
  if (m.userData.shimmer) return;
  m.userData.shimmer = true;
  m.customProgramCacheKey = () => "wing-shimmer";
  m.onBeforeCompile = (s) => {
    s.fragmentShader = s.fragmentShader
      .replace(
        "#include <lights_fragment_end>",
        `#include <lights_fragment_end>
        #if NUM_DIR_LIGHTS > 0
        {
          // ปีกบาง แดดส่องด้านหลังลอดมาถึงด้านนี้
          // เกล็ดสีดำดูดแสง ไม่มีเงาขาวปนจนซีดเป็นเทา
          float lit = smoothstep( 0.01, 0.14, max( diffuseColor.r, max( diffuseColor.g, diffuseColor.b ) ) );
          reflectedLight.directSpecular *= 0.12 + 0.88 * lit;
          reflectedLight.indirectSpecular *= 0.12 + 0.88 * lit;
          // ปีกวาวสะท้อนเป็นสีของมันเอง เกินนี้จอตัดเป็นขาวทั้งแผ่น
          vec3 own = min( reflectedLight.directSpecular, diffuseColor.rgb * 0.7 );
          reflectedLight.directSpecular = mix( reflectedLight.directSpecular, own, step( 0.02, metalnessFactor ) );
          float through = saturate( - dot( normal, directionalLights[ 0 ].direction ) );
          reflectedLight.directDiffuse += ( diffuseColor.rgb + 0.02 ) * directionalLights[ 0 ].color * through * 0.55 * RECIPROCAL_PI;
        }
        #endif`,
      )
      .replace(
        "#include <normal_fragment_maps>",
        `#include <normal_fragment_maps>
      {
        vec3 dye = diffuseColor.rgb;
        float blue = smoothstep( 0.10, 0.40, dye.b - 1.6 * dye.r ) * smoothstep( 0.0, 0.15, dye.b - 0.8 * dye.g );
        float green = smoothstep( 0.10, 0.35, dye.g - 2.5 * dye.r ) * ( 1.0 - blue );
        float facing = saturate( dot( normal, normalize( vViewPosition ) ) );
        vec3 hue = mix( vec3( 0.07, 0.015, 0.62 ), vec3( 0.0, 0.27, 1.0 ), smoothstep( 0.10, 0.85, facing ) );
        // ฟ้าอมม่วงคงสีของมันเอง ไม่ย้อมเป็นฟ้ามอร์โฟ
        hue = mix( hue, dye * 1.25, smoothstep( 0.06, 0.12, dye.r ) );
        // จอปรับแสงแล้วสีจืดลง กดสีเข้มกับแดงลงก่อนให้ออกมาตรงภาพจริง
        diffuseColor.rgb = pow( diffuseColor.rgb, vec3( 1.22 ) );
        diffuseColor.rgb = mix( diffuseColor.rgb, hue * ( 0.15 + 0.95 * diffuseColor.b ), blue * 0.62 );
        // หางติ่งมรกต มองเฉียงแล้วเขียวกลายเป็นฟ้า
        diffuseColor.rgb = mix( diffuseColor.rgb, mix( vec3( 0.005, 0.16, 0.55 ), vec3( 0.01, 0.62, 0.24 ), smoothstep( 0.15, 0.75, facing ) ) * ( 0.25 + dye.g ), green * 0.7 );
        float metal = max( blue, green );
        metalnessFactor = mix( metalnessFactor, 0.45, metal );
        roughnessFactor = mix( 0.7, 0.36, metal );
      }`,
      );
  };
}
