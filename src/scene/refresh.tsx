import * as THREE from "three";

/** แสงขยับน้อยกว่านี้ยังไม่ต้องคิดเงาใหม่ เรเดียน */
const SHADOW_TURN = 0.0025;
const SHADOW_MS = 330;
const MIRROR_MS = 900;

/** จำว่าเงากับภาพสะท้อนฟ้าเก่าแล้วหรือยัง สองอย่างนี้แพง จึงทำใหม่เป็นระยะ ไม่ใช่ทุกเฟรม */
export class Refresh {
  private lastLight = new THREE.Vector3();
  private shadowAt = 0;
  private mirrorAt = 0;
  private mirrorStale = true;

  /** ของในฉากเปลี่ยน เงาต้องคิดใหม่รอบหน้า */
  dropShadow() {
    this.shadowAt = 0;
    this.lastLight.set(0, 0, 0);
  }

  /** ฟ้าเปลี่ยน ภาพสะท้อนต้องทำใหม่ now คือไม่ต้องรอครบระยะ */
  dropMirror(now = false) {
    this.mirrorStale = true;
    if (now) this.mirrorAt = 0;
  }

  /** แสงหลักย้ายไปไกลพอจะต้องคิดเงาใหม่หรือยัง */
  moved(toLight: THREE.Vector3): boolean {
    if (this.lastLight.distanceTo(toLight) <= SHADOW_TURN) return false;
    this.lastLight.copy(toLight);
    return true;
  }

  /** ถึงเวลาคิดเงาใหม่หรือยัง เงาเปลี่ยนแล้วภาพสะท้อนต้องเปลี่ยนตาม */
  shadowDue(ms: number, toLight: THREE.Vector3): boolean {
    if (ms - this.shadowAt < SHADOW_MS || !this.moved(toLight)) return false;
    this.shadowAt = ms;
    this.mirrorStale = true;
    return true;
  }

  mirrorDue(ms: number): boolean {
    if (!this.mirrorStale || (this.mirrorAt > 0 && ms - this.mirrorAt < MIRROR_MS)) return false;
    this.mirrorAt = ms;
    this.mirrorStale = false;
    return true;
  }
}
