"""ปั้นตัวผีเสื้อใน Blender หัวหันไปทาง -Y ปีกสี่ข้างเป็นชิ้นแยก จุดหมุนอยู่โคนปีก

build(ชื่อ, โฟลเดอร์ลาย)              ตัวเต็ม ลงฉากของตัวเอง
build(ชื่อ, โฟลเดอร์ลาย, light=True)  ตัวเบา ใช้ตอนอยู่ไกลหรือบินเป็นฝูง
export(ชื่อ, ที่อยู่, light)            ไฟล์ .glb หน่วยเมตร ขนาดจริงของชนิดนั้น
"""
import math
import os

import numpy as np

from clay import Clay
from kinds import KINDS, wings_of
from torso import feelers, legs, trunk
from wings import HINGE, step


def swell(w, a, u):
    """ปีกโป่งสูงแค่ไหนที่มุม a กับระยะ u จากโคน 0 ถึงขอบ 1"""
    t, reach = w.along(a), w.rim(a)
    # หางยื่นไกลกว่าขอบปีกปกติ คิดความโค้งจากระยะจริง ไม่งั้นเกิดรอยพับจากโคนถึงหาง
    q = u * reach / np.minimum(reach, 1.22 * np.median(w.rim(np.linspace(w.low, w.high, 200))))
    near_rim, q = np.minimum(q, 1), np.where(q > 1, 1 + 0.25 * (q - 1), q)
    fold = np.cos((t - 0.012) / 0.976 * w.lanes * 2 * math.pi)
    z = 0.42 * np.sin(q * math.pi * 0.62) * (0.35 + 0.65 * t) - 0.30 * q**3 + 0.020 * fold * near_rim * (1 - 0.35 * near_rim)
    return z, near_rim


# ท่ากางบนเว็บยกปีกหน้าสูงกว่าปีกหลังเท่านี้ เรเดียน (INNER ใน insectPose.tsx)
LIFT = 0.09


def tucked(w, a, u):
    """ความสูงของปีกหลัง ขอบหน้าสอดอยู่ใต้ปีกหน้า"""
    z, near_rim = swell(w, a, u)
    return z - 0.42 * step(0.55, 1.0, w.along(a)) * near_rim - 0.10 * (0.3 + near_rim)


def slope(w, a, u):
    """ทรงของการกดปีกหลังลง ไล่ทั้งแผ่นจากขอบหลังไปขอบหน้า กดแค่แถบเดียวแล้วเห็นเป็นสันบนปีก"""
    return step(0.0, 0.80, w.along(a)) * swell(w, a, u)[1]


def drop(w, fore):
    """ต้องกดปีกหลังลงอีกเท่าไหร่ถึงไม่ทะลุปีกหน้าตอนกาง ศูนย์คือไม่ต้องกด"""
    a, u = np.meshgrid(np.linspace(w.low, w.high, 90), np.linspace(0.15, 1.0, 24))
    x, y = w.root[0] + np.cos(a) * w.rim(a) * u, w.root[1] + np.sin(a) * w.rim(a) * u
    dx, dy = x - fore.root[0], y - fore.root[1]
    b, r = np.arctan2(dy, dx), np.hypot(dx, dy)
    under = (b > fore.low) & (b < fore.high)
    rim = fore.rim(np.clip(b, fore.low, fore.high))
    under &= (r < rim) & (slope(w, a, u) > 0.35)
    over = tucked(w, a, u) - swell(fore, np.clip(b, fore.low, fore.high), np.minimum(r / rim, 1))[0] - LIFT * x + 0.05
    return float(np.clip((over / np.maximum(slope(w, a, u), 0.35))[under].max(initial=0.0), 0, 1.2))


def wing_mesh(w, side, column, light, fore=None):
    """ปีกสองหน้า บนกับล่างห่างกันนิดเดียว โค้งและย่นตามเส้นปีก fore คือปีกหน้าที่ปีกหลังต้องสอดอยู่ใต้"""
    clay = Clay(light)
    rows = np.array([0.0, 0.42, 0.78, 1.0]) if light else np.linspace(0.0, 1.0, 20) ** 0.85
    a = w.columns(18 if light else 96)
    down = drop(w, fore) if fore else 0.0
    for top in (True, False):
        pts = []
        for u in rows:
            x = w.root[0] + np.cos(a) * w.rim(a) * u
            y = w.root[1] + np.sin(a) * w.rim(a) * u
            z, near_rim = swell(w, a, u)
            if fore:
                z = tucked(w, a, u) - down * slope(w, a, u)
            z = z + (0.012 if top else -0.012) * (1 - near_rim**6)
            pts.append(np.stack([side * x - side * HINGE, -y + w.root[1], z], 1))
            pu, pv = w.uv(x, y)
            clay.uv += [((column + p) / 2, (q + (1 if top else 0)) / 2) for p, q in zip(pu, pv)]
        clay.grid(pts, [(1, 1, 1)] * len(rows), loop=False, flip=top != (side > 0))
    return clay


def scene_name(name, light=False):
    return f"ผีเสื้อ {KINDS[name]['label']}{' ตัวเบา' if light else ''}"


def clean(scene):
    import bpy

    for o in list(scene.collection.all_objects):
        data = o.data
        bpy.data.objects.remove(o, do_unlink=True)
        if data and data.users == 0:
            getattr(bpy.data, {"MESH": "meshes", "CAMERA": "cameras", "LIGHT": "lights"}[data.id_type if data.id_type in ("MESH", "CAMERA", "LIGHT") else "MESH"]).remove(data)
    bpy.data.scenes.remove(scene)


def build(name, folder, light=False):
    import bpy

    label = scene_name(name, light)
    if label in bpy.data.scenes:
        clean(bpy.data.scenes[label])
    scene = bpy.data.scenes.new(label)

    def material(tag, rough, image=None):
        m = bpy.data.materials.new(f"{tag} {label}")
        m.use_nodes = True
        nodes, links = m.node_tree.nodes, m.node_tree.links
        bsdf = next(n for n in nodes if n.type == "BSDF_PRINCIPLED")
        bsdf.inputs["Roughness"].default_value = rough
        source = nodes.new("ShaderNodeTexImage" if image else "ShaderNodeVertexColor")
        if image:
            source.image, m.use_backface_culling = image, True
        else:
            source.layer_name = "Color"
        links.new(source.outputs["Color"], bsdf.inputs["Base Color"])
        # ปีกแก้วมีส่วนใส ชนิดอื่นไม่ต่อช่องนี้ ไฟล์จะได้เป็นผิวทึบ
        if image and "solid" in KINDS[name]:
            links.new(source.outputs["Alpha"], bsdf.inputs["Alpha"])
        return m

    def place(clay, tag, skin):
        mesh = bpy.data.meshes.new(f"{tag} {label}")
        mesh.from_pydata([tuple(v) for v in clay.v], [], clay.f)
        mesh.validate()
        if clay.uv:
            layer, ids = mesh.uv_layers.new(name="UVMap"), np.empty(len(mesh.loops), int)
            mesh.loops.foreach_get("vertex_index", ids)
            layer.uv.foreach_set("vector", np.array(clay.uv, np.float32)[ids].ravel())
        else:
            layer = mesh.color_attributes.new("Color", "FLOAT_COLOR", "POINT")
            layer.data.foreach_set("color", np.hstack([np.array(clay.c, np.float32), np.ones((len(clay.c), 1), np.float32)]).ravel())
        mesh.shade_smooth()
        mesh.materials.append(skin)
        o = bpy.data.objects.new(f"{tag} {label}", mesh)
        # ชื่อชิ้นที่ตัวส่งออกใช้ ชื่อในไฟล์ .blend ซ้ำกันข้ามฉากไม่ได้
        o["part"] = tag
        scene.collection.objects.link(o)
        return o

    image = bpy.data.images.load(os.path.join(folder, f"{name}{'-light' if light else ''}.png"), check_existing=False)
    image.name = f"ลายปีก {label}"
    image.pack()
    wings, skin = material("wing", 0.42, image), material("body", 0.62)
    clay, look = Clay(light), KINDS[name]["body"]
    trunk(clay, look, np.random.default_rng(3))
    feelers(clay, look)
    body = place(clay, "body", skin)
    # ขาสองแบบ ยืนกับพับเก็บตอนบิน หน้าเว็บเปิดทีละแบบ
    for tag, tucked in (("legs", False), ("legs-up", True)):
        limb = Clay(light)
        legs(limb, look, KINDS[name]["walks"], tucked)
        place(limb, tag, skin).parent = body
    for column, w in enumerate(wings_of(name)):
        for side, tag in ((1, "L"), (-1, "R")):
            o = place(wing_mesh(w, side, column, light, wings_of(name)[0] if w.hind else None), f"{'hind' if w.hind else 'fore'}-{tag}", wings)
            o.location, o.parent = (side * HINGE, -w.root[1], 0.20), body
    return scene


def export(name, path, light=False):
    import bpy

    scene = bpy.data.scenes[scene_name(name, light)]
    window = bpy.context.window
    before, window.scene = window.scene, scene
    parts = [o for o in scene.objects if o.get("part")]
    kept = [(o, o.name, o.rotation_euler.copy()) for o in parts]
    body = next(o for o in parts if o["part"] == "body")
    for o in scene.objects:
        o.select_set(o in parts)
    for o in parts:
        o.name, o.rotation_euler = f"{o['part']}", (0, 0, 0)
        o["node"] = o["part"]
    body.scale = (0.01 * KINDS[name]["size"],) * 3
    bpy.ops.export_scene.gltf(filepath=path, export_format="GLB", use_selection=True, export_yup=True, export_animations=False, export_image_format="WEBP", export_image_quality=88, export_vertex_color="MATERIAL", use_active_scene=True)
    body.scale = (1, 1, 1)
    for o, label, turn in kept:
        o.name, o.rotation_euler = label, turn
    window.scene = before
    return os.path.getsize(path)
