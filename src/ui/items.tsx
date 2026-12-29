import type { Animal } from "../engine/types";
import type { ViewName } from "../scene/views";

/** ชิ้นนี้ปั้นมาจากไหน */
export type Source =
  | { from: "item"; name: string }
  | { from: "animal"; kind: Animal; male: boolean }
  | { from: "bug"; kind: number }
  /** โมเดลที่ปั้นใน Blender ไฟล์อยู่ public/models มีตัวเต็มกับตัวเบา (-light) */
  | { from: "file"; file: string }
  | { from: "tree" };

/** ชนิดของตัวจริงที่ใช้เป็นแม่แบบ ที่มาอยู่ models/butterflies/SPECIES.md */
export interface Species {
  latin: string;
  /** ชื่อไทย ว่างคือไม่มีในไทยและหาชื่อไทยไม่เจอ */
  thai: string;
  english: string;
  range: string;
}

export interface Piece {
  key: string;
  label: string;
  species?: Species;
  source: Source;
  /** ท่าที่เลือกได้ เลขตรงกับ animal_pose ฝั่ง Rust */
  acts?: { value: number; label: string; aloft?: boolean }[];
  /** วางอยู่บนกิ่งไม้ที่รองไว้ ซ่อนกิ่งได้ */
  perched?: boolean;
  /** สุ่มแล้วได้ตัวอื่นของชนิดเดียวกัน */
  varied: boolean;
  /** ไปดูตัวจริงในป่าได้จากมุมไหน */
  home: ViewName;
  /** มุมก้มของกล้องตอนเริ่ม เรเดียน */
  lift?: number;
}

const item = (name: string, label: string, home: ViewName, more: Partial<Piece> = {}): Piece => ({
  key: name,
  label,
  source: { from: "item", name },
  varied: true,
  home,
  ...more,
});
const animal = (key: string, label: string, kind: Animal, acts: [number, string][], male = false): Piece => ({
  key,
  label,
  source: { from: "animal", kind, male },
  acts: acts.map(([value, label]) => ({ value, label, aloft: label === "บิน" })),
  varied: kind === "bird",
  home: "floor",
  lift: 0.16,
});
const bug = (key: string, label: string, kind: number): Piece => ({
  key,
  label,
  source: { from: "bug", kind },
  varied: kind < 3,
  home: "floor",
  lift: 0.7,
});

const butterfly = (
  name: string,
  label: string,
  latin: string,
  thai: string,
  english: string,
  range: string,
): Piece => ({
  key: `butterfly-${name}`,
  label,
  species: { latin, thai, english, range },
  source: { from: "file", file: `butterfly-${name}` },
  acts: [
    { value: 0, label: "กางปีก" },
    { value: 1, label: "เกาะพัก" },
    { value: 2, label: "บิน" },
    { value: 3, label: "หุบปีก" },
  ],
  varied: false,
  home: "floor",
  lift: 0.75,
});

const FOUR_LEGS: [number, string][] = [
  [0, "ยืน"],
  [1, "เดิน"],
  [2, "วิ่ง"],
  [3, "ก้มกิน"],
];
const perched = { perched: true };

/** ทุกชิ้นในป่า แบ่งหมวดตามที่ที่มันอยู่ */
export const GROUPS: { title: string; pieces: Piece[] }[] = [
  {
    title: "สัตว์",
    pieces: [
      animal("deer-m", "กวางตัวผู้", "deer", FOUR_LEGS, true),
      animal("deer-f", "กวางตัวเมีย", "deer", FOUR_LEGS),
      animal("rabbit", "กระต่าย", "rabbit", FOUR_LEGS),
      animal("hedgehog", "เม่น", "hedgehog", FOUR_LEGS),
      animal("squirrel", "กระรอก", "squirrel", [
        [0, "นั่งแทะ"],
        [2, "วิ่ง"],
      ]),
      animal("bird", "นก", "bird", [
        [0, "เกาะ"],
        [2, "บิน"],
        [3, "กกไข่"],
      ]),
    ],
  },
  {
    title: "ผีเสื้อ",
    pieces: [
      butterfly(
        "blue",
        "มอร์โฟน้ำเงิน",
        "Morpho peleides",
        "",
        "Peleides blue morpho",
        "เม็กซิโก อเมริกากลาง และตอนเหนือของอเมริกาใต้",
      ),
      butterfly("viceroy", "ส้มลายดำ", "Limenitis archippus", "", "Viceroy", "อเมริกาเหนือ"),
      butterfly("tiger", "หางติ่งลายเสือ", "Papilio glaucus", "", "Eastern tiger swallowtail", "ตะวันออกของอเมริกาเหนือ"),
      butterfly("birdwing", "ถุงทอง", "Troides helena", "ผีเสื้อถุงทองป่าสูง", "Common birdwing", "มีในไทย เป็นสัตว์คุ้มครอง"),
      butterfly("peacock", "นกยูง", "Aglais io", "", "European peacock", "ยุโรปและเขตอบอุ่นของเอเชียถึงญี่ปุ่น"),
      butterfly(
        "kite",
        "ร่อนลมขาวดำ",
        "Idea leuconoe",
        "ผีเสื้อร่อนลมสยาม",
        "Paper kite",
        "เอเชียตะวันออกเฉียงใต้ ในไทยเคยพบทางตะวันออก",
      ),
      butterfly(
        "emerald",
        "หางติ่งมรกต",
        "Papilio palinurus",
        "ผีเสื้อหางติ่งสะพายเขียว",
        "Emerald swallowtail",
        "เอเชียตะวันออกเฉียงใต้ เมียนมาถึงบอร์เนียว",
      ),
      butterfly(
        "jezebel",
        "หนอนกาฝาก",
        "Delias hyparete",
        "ผีเสื้อหนอนกาฝากธรรมดา",
        "Painted jezebel",
        "มีในไทย พบทั่วเอเชียตะวันออกเฉียงใต้",
      ),
      butterfly("zebra", "ม้าลายปีกยาว", "Heliconius charithonia", "", "Zebra longwing", "อเมริกาใต้ขึ้นไปถึงเทกซัสและฟลอริดา"),
      butterfly(
        "leaf",
        "ใบไม้แห้ง",
        "Kallima inachus",
        "ผีเสื้อใบไม้ใหญ่อินเดีย",
        "Orange oakleaf",
        "มีในไทย พบในเขตร้อนของเอเชียถึงญี่ปุ่น",
      ),
      butterfly("owl", "ตานกฮูก", "Caligo memnon", "", "Giant owl", "เม็กซิโกถึงอเมริกาใต้ตอนเหนือ"),
      butterfly(
        "eighty",
        "แปดสิบแปด",
        "Diaethria clymena",
        "",
        "Cramer's eighty-eight",
        "อเมริกาใต้ หลงไปถึงฟลอริดาเป็นครั้งคราว",
      ),
      butterfly("glass", "ปีกแก้ว", "Greta oto", "", "Glasswing", "อเมริกากลาง เม็กซิโกถึงปานามา"),
      butterfly(
        "mourning",
        "กำมะหยี่ขอบครีม",
        "Nymphalis antiopa",
        "",
        "Mourning cloak",
        "อเมริกาเหนือ ยุโรป และเขตอบอุ่นของเอเชีย",
      ),
      butterfly("postman", "โพสต์แมน", "Heliconius melpomene", "", "Postman butterfly", "อเมริกากลางถึงอเมริกาใต้"),
      butterfly(
        "clipper",
        "ช่างร่อน",
        "Parthenos sylvia",
        "ผีเสื้อช่างร่อน",
        "Clipper",
        "มีในไทย พบในเอเชียใต้และเอเชียตะวันออกเฉียงใต้",
      ),
      butterfly(
        "jay",
        "จุดเขียว",
        "Graphium agamemnon",
        "ผีเสื้อหนอนจำปีธรรมดา",
        "Tailed jay",
        "มีในไทย พบตั้งแต่อินเดียถึงออสเตรเลีย",
      ),
      butterfly(
        "brooke",
        "ราชาบรูก",
        "Trogonoptera brookiana",
        "",
        "Rajah Brooke's birdwing",
        "คาบสมุทรไทยมลายู บอร์เนียว และสุมาตรา",
      ),
      butterfly("apollo", "อะพอลโล", "Parnassius apollo", "", "Apollo", "ภูเขาในยุโรปและเอเชียกลาง"),
      butterfly(
        "orangetip",
        "ปลายปีกส้มใหญ่",
        "Hebomoia glaucippe",
        "ผีเสื้อปลายปีกส้มใหญ่",
        "Great orange tip",
        "มีในไทย พบในเอเชียใต้ถึงญี่ปุ่นตอนใต้",
      ),
      butterfly(
        "dragon",
        "หางมังกรขาว",
        "Lamproptera curius",
        "ผีเสื้อหางมังกรขาว",
        "White dragontail",
        "มีในไทย พบในเอเชียใต้และเอเชียตะวันออกเฉียงใต้",
      ),
      butterfly("malachite", "หยกมาลาไคต์", "Siproeta stelenes", "", "Malachite", "บราซิลขึ้นไปถึงเทกซัสและฟลอริดา"),
      butterfly("ulysses", "ยูลิสซิส", "Papilio ulysses", "", "Ulysses butterfly", "ออสเตรเลีย อินโดนีเซียตะวันออก นิวกินี"),
      butterfly(
        "map",
        "แผนที่",
        "Cyrestis thyodamas",
        "ผีเสื้อแผนที่ธรรมดา",
        "Common map",
        "มีในไทย พบในเอเชียใต้และเอเชียตะวันออกเฉียงใต้",
      ),
      butterfly("icarus", "ฟ้าเล็ก", "Polyommatus icarus", "", "Common blue", "ยุโรป แอฟริกาเหนือ และเอเชีย"),
      butterfly("violet", "หางติ่งม่วง", "Graphium weiskei", "", "Purple spotted swallowtail", "ภูเขาสูงของนิวกินี"),
      butterfly(
        "lacewing",
        "กะทกรกแดง",
        "Cethosia biblis",
        "ผีเสื้อกะทกรกแดง",
        "Red lacewing",
        "มีในไทย พบในเอเชียใต้และเอเชียตะวันออกเฉียงใต้",
      ),
      butterfly("pansy", "แพนซีฟ้า", "Junonia orithya", "ผีเสื้อแพนซีฟ้า", "Blue pansy", "มีในไทย พบตั้งแต่แอฟริกาถึงออสเตรเลีย"),
      butterfly(
        "plain",
        "หนอนใบรักธรรมดา",
        "Danaus chrysippus",
        "ผีเสื้อหนอนใบรักธรรมดา",
        "Plain tiger",
        "มีในไทย พบในเอเชีย แอฟริกา และออสเตรเลีย",
      ),
      butterfly(
        "tigerline",
        "หนอนข้าวสารลายเสือ",
        "Danaus genutia",
        "ผีเสื้อหนอนข้าวสารลายเสือ",
        "Common tiger",
        "มีในไทย พบในเอเชียใต้ถึงออสเตรเลีย",
      ),
      butterfly(
        "lime",
        "หนอนมะนาว",
        "Papilio demoleus",
        "ผีเสื้อหนอนมะนาว",
        "Lime butterfly",
        "มีในไทย พบในเอเชียถึงออสเตรเลีย",
      ),
      butterfly("mormon", "บลูมอร์มอน", "Papilio polymnestor", "", "Blue Mormon", "อินเดียใต้และศรีลังกา"),
      butterfly(
        "almana",
        "แพนซีมยุรา ฤดูฝน",
        "Junonia almana",
        "ผีเสื้อแพนซีมยุรา",
        "Peacock pansy",
        "มีในไทย พบในเอเชียใต้ถึงญี่ปุ่น",
      ),
      butterfly(
        "almanadry",
        "แพนซีมยุรา ฤดูแล้ง",
        "Junonia almana",
        "ผีเสื้อแพนซีมยุรา",
        "Peacock pansy",
        "มีในไทย พบในเอเชียใต้ถึงญี่ปุ่น",
      ),
      butterfly("machaon", "หางติ่งโลกเก่า", "Papilio machaon", "", "Old World swallowtail", "ยุโรป เอเชีย และอเมริกาเหนือ"),
      butterfly("monarch", "โมนาร์ช", "Danaus plexippus", "", "Monarch", "ทวีปอเมริกา แพร่ไปออสเตรเลียและหมู่เกาะแปซิฟิก"),
      butterfly("ilia", "จักรพรรดิม่วงเล็ก", "Apatura ilia", "", "Lesser purple emperor", "ยุโรปถึงเอเชียตะวันออก"),
    ],
  },
  {
    title: "แมลง",
    pieces: [
      bug("butterfly", "ผีเสื้อ", 0),
      bug("moth", "ผีเสื้อกลางคืน", 1),
      bug("dragonfly", "แมลงปอ", 2),
      bug("bee", "ผึ้ง", 3),
      bug("gnat", "แมลงหวี่", 4),
      bug("firefly", "หิ่งห้อย", 5),
    ],
  },
  {
    title: "ต้นไม้",
    pieces: [
      { key: "big", label: "ต้นใหญ่กลางลาน", source: { from: "tree" }, varied: false, home: "photo", lift: 0.08 },
      item("broadleaf", "ไม้ใบกว้าง", "right"),
      item("giant", "ไม้ยางสูง", "right"),
      item("birch", "ไม้เปลือกขาว", "right"),
      item("umbrella", "ไม้ทรงร่ม", "right"),
      item("blossom", "ไม้ดอก", "right"),
      item("fir", "สน", "right"),
      item("palm", "ปาล์ม", "right"),
      item("bamboo", "ไผ่", "right"),
      item("snag", "ไม้ยืนตาย", "right"),
      item("sapling", "กล้าไม้", "right"),
    ],
  },
  {
    title: "ของบนต้นไม้",
    pieces: [
      item("nest", "รังนกกับไข่", "nest", { ...perched, lift: 0.7 }),
      item("treefern", "เฟิร์นเกาะกิ่ง", "under", perched),
      item("strapfern", "เฟิร์นข้าหลวง", "under", perched),
      item("orchid", "กล้วยไม้", "under", perched),
      item("epiphyte", "พืชต้นเล็ก", "under", perched),
      item("tuft", "มอสฟู", "bark", perched),
      item("beard", "ฝอยลม", "under", perched),
      item("bracket", "เห็ดหิ้ง", "bark", perched),
      item("vine", "เถาห้อย", "photo"),
    ],
  },
  {
    title: "ของบนพื้นป่า",
    pieces: [
      item("cover", "ไม้คลุมดิน", "floor"),
      item("grass", "หญ้า", "floor"),
      item("weeds", "วัชพืช", "floor"),
      item("daisy", "ดอกไม้ขาว", "floor"),
      item("violet", "ดอกไม้ม่วง", "floor"),
      item("floorfern", "เฟิร์นพื้น", "floor"),
      item("litter", "ใบไม้แห้ง", "floor", { lift: 0.6 }),
      item("stone", "หิน", "floor"),
      item("mushroom", "เห็ด", "floor"),
      item("log", "ขอนไม้", "floor", { lift: 0.35 }),
      item("twig", "กิ่งแห้ง", "floor", { lift: 0.5 }),
    ],
  },
];

export const PIECES = GROUPS.flatMap((g) => g.pieces);
