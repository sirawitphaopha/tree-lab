import init, {
  FloorParams,
  Studio,
  TreeParams,
  animal_joints,
  build_animal,
  build_floor,
  build_item,
  build_woods,
  leaf_sheet_width,
  paint_bark,
  paint_leaves,
  photo_camera,
  type MeshOut,
} from "../../engine/pkg/tree_engine.js";
import wasmUrl from "../../engine/pkg/tree_engine_bg.wasm?url";
import {
  ANIMALS,
  FLOOR_KEYS,
  TREE_KEYS,
  type Ask,
  type FloorSettings,
  type MeshData,
  type Params,
  type Reply,
} from "./types";

const ready = init({ module_or_path: wasmUrl });
let studio: Studio | null = null;
const post = self.postMessage.bind(self) as (m: Reply, o?: { transfer: Transferable[] }) => void;

/** ใส่ค่าลงกล่องของ Rust ใช้เสร็จแล้วคืนหน่วยความจำ */
function withTree<T>(v: Params, use: (p: TreeParams) => T): T {
  const p = new TreeParams();
  for (const k of TREE_KEYS) p[k] = v[k];
  const out = use(p);
  p.free();
  return out;
}
function withFloor<T>(v: FloorSettings, use: (p: FloorParams) => T): T {
  const p = new FloorParams();
  for (const k of FLOOR_KEYS) p[k] = v[k];
  const out = use(p);
  p.free();
  return out;
}

function read(out: MeshOut): MeshData {
  const data = {
    positions: out.positions(),
    normals: out.normals(),
    uvs: out.uvs(),
    colors: out.colors(),
    indices: out.indices(),
  };
  out.free();
  return data as MeshData;
}

function defaults() {
  const [t, f] = [new TreeParams(), new FloorParams()];
  const tree = Object.fromEntries(TREE_KEYS.map((k) => [k, t[k]])) as Params;
  const floor = Object.fromEntries(FLOOR_KEYS.map((k) => [k, f[k]])) as FloorSettings;
  t.free();
  f.free();
  return { tree, floor };
}

function work(m: Ask): object {
  switch (m.job) {
    case "hello":
      return { ...defaults(), camera: Array.from(photo_camera()) };
    case "tree": {
      const s = (studio ??= new Studio());
      const out = withTree(m.ask.params, (p) => s.build(p, m.ask.rough));
      const give = {
        wood: read(out.wood()),
        leaves: read(out.leaves()),
        solid: read(out.solid()),
        nest: Array.from(s.nest()),
      };
      out.free();
      return give;
    }
    case "bark": {
      const { size, from, to } = m.ask;
      const out = withTree(m.ask.params, (p) => paint_bark(size, from, to, p));
      const give = { size, color: out.color(), normal: out.normal(), surface: out.surface() };
      out.free();
      return give;
    }
    case "floor": {
      const out = withFloor(m.ask, build_floor);
      const give = {
        wood: read(out.wood()),
        leaves: read(out.leaves()),
        solid: read(out.solid()),
        soil: read(out.soil()),
      };
      out.free();
      return give;
    }
    case "woods": {
      const out = withFloor(m.ask, build_woods);
      const give = { wood: read(out.wood()), leaves: read(out.leaves()) };
      out.free();
      return give;
    }
    case "item": {
      const out = build_item(m.ask.name, m.ask.seed);
      const give = {
        wood: read(out.wood()),
        leaves: read(out.leaves()),
        solid: read(out.solid()),
        base: read(out.soil()),
      };
      out.free();
      return give;
    }
    case "zoo": {
      const zoo = ANIMALS.map((_, kind) => ({ skin: read(build_animal(kind)), joints: animal_joints(kind) }));
      return { zoo };
    }
    case "sheet":
      return { sheet: paint_leaves(m.ask.seed), width: leaf_sheet_width() };
  }
}

/** ย้ายก้อนข้อมูลไปทั้งก้อน ไม่คัดลอกซ้ำ */
function buffers(v: object): Transferable[] {
  return Object.values(v).flatMap((x) =>
    ArrayBuffer.isView(x) ? [x.buffer as ArrayBuffer] : x && typeof x === "object" ? buffers(x) : [],
  );
}

self.onmessage = async (e: MessageEvent<Ask>) => {
  const { id } = e.data;
  try {
    await ready;
    const give = work(e.data);
    post({ id, give }, { transfer: buffers(give) });
  } catch (err) {
    post({ id, error: err instanceof Error ? err.message : String(err) });
  }
};
