import * as THREE from "three";

/** เปิดไฟล์ .glb กลับมานับของข้างใน ใช้ตอนตรวจงาน */
export async function inspectGlb(file: ArrayBuffer) {
  const { GLTFLoader } = await import("three/examples/jsm/loaders/GLTFLoader.js");
  const { scene } = await new GLTFLoader().parseAsync(file.slice(0), "");
  const parts: object[] = [];
  scene.traverse((o) => {
    if (!(o instanceof THREE.Mesh)) return;
    const m = o.material as THREE.MeshStandardMaterial;
    const size = (t: THREE.Texture | null) =>
      t ? `${(t.image as { width: number }).width}x${(t.image as { height: number }).height}` : "ไม่มี";
    parts.push({
      name: o.name,
      triangles: (o.geometry.index?.count ?? 0) / 3,
      attributes: Object.keys(o.geometry.attributes).join(" "),
      color: size(m.map),
      normal: size(m.normalMap),
      surface: size(m.roughnessMap),
      cut: m.alphaTest,
    });
  });
  const box = new THREE.Box3().setFromObject(scene);
  return {
    mb: +(file.byteLength / 1048576).toFixed(1),
    size: box
      .getSize(new THREE.Vector3())
      .toArray()
      .map((v) => +v.toFixed(1)),
    parts,
  };
}
