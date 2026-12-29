/** ค่าปรับที่ส่งเข้าเครื่องปั้นต้นไม้ ค่าตั้งต้นอยู่ฝั่ง Rust ที่เดียว */
export const TREE_KEYS = [
  "thickness",
  "crook",
  "lumps",
  "twigs",
  "detail",
  "seed",
  "bark_scale",
  "bark_depth",
  "lichen",
  "moss",
  "warmth",
  "leaves",
  "vines",
  "leaf_size",
  "leaf_tone",
  "tufts",
  "ferns",
  "epiphytes",
  "orchids",
  "beard",
  "brackets",
  "eggs",
] as const;
export const FLOOR_KEYS = [
  "seed",
  "relief",
  "cover",
  "grass",
  "weeds",
  "flowers",
  "ferns",
  "saplings",
  "litter",
  "stones",
  "mushrooms",
  "logs",
  "forest",
  "variety",
] as const;

export type TreeKey = (typeof TREE_KEYS)[number];
export type FloorKey = (typeof FLOOR_KEYS)[number];
export type Params = Record<TreeKey, number>;
export type FloorSettings = Record<FloorKey, number>;

export interface MeshData {
  positions: Float32Array;
  normals: Float32Array;
  uvs: Float32Array;
  colors: Float32Array;
  indices: Uint32Array;
}

export interface Hello {
  tree: Params;
  floor: FloorSettings;
  /** [x, y, z, มุมเงย, มุมมองแนวตั้งเป็นองศา] ของกล้องที่ถ่ายภาพต้นฉบับ */
  camera: number[];
}
export interface TreeData {
  wood: MeshData;
  leaves: MeshData;
  solid: MeshData;
  /** ตำแหน่งรังนก [x, y, z] */
  nest: number[];
}
export interface FloorData {
  wood: MeshData;
  leaves: MeshData;
  solid: MeshData;
  soil: MeshData;
}
export interface WoodsData {
  wood: MeshData;
  leaves: MeshData;
}
/** ของชิ้นเดียว base คือกิ่งที่รองไว้ ไม่ใช่ส่วนของชิ้น */
export interface ItemData {
  wood: MeshData;
  leaves: MeshData;
  solid: MeshData;
  base: MeshData;
}
export interface BarkData {
  size: number;
  color: Uint8Array;
  normal: Uint8Array;
  surface: Uint8Array;
}
/** ชื่อเรียงตามเลขชนิดฝั่ง Rust */
export const ANIMALS = ["deer", "rabbit", "hedgehog", "squirrel", "bird"] as const;
export type Animal = (typeof ANIMALS)[number];

export interface ZooData {
  /** ผิวทั้งตัวของแต่ละชนิด กับจำนวนข้อต่อ */
  zoo: { skin: MeshData; joints: number }[];
}
export interface SheetData {
  sheet: Uint8Array;
  width: number;
}

export interface Jobs {
  hello: { ask: null; give: Hello };
  tree: { ask: { params: Params; rough: boolean }; give: TreeData };
  bark: { ask: { size: number; from: number; to: number; params: Params }; give: BarkData };
  floor: { ask: FloorSettings; give: FloorData };
  woods: { ask: FloorSettings; give: WoodsData };
  sheet: { ask: { seed: number }; give: SheetData };
  zoo: { ask: null; give: ZooData };
  item: { ask: { name: string; seed: number }; give: ItemData };
}
export type JobName = keyof Jobs;
export type Ask = { [K in JobName]: { id: number; job: K; ask: Jobs[K]["ask"] } }[JobName];
export type Reply = { id: number; give?: unknown; error?: string };
