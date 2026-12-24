import { mkdirSync, writeFileSync } from "node:fs";
import { basename, join } from "node:path";
import react from "@vitejs/plugin-react";
import tailwindcss from "@tailwindcss/vite";
import { defineConfig } from "vite";

// รับภาพหน้าจอจากโครมมาเก็บเป็นไฟล์ ใช้ตอนตรวจงานเท่านั้น ไม่ติดไปกับเว็บที่ build
function devshot() {
  const dir = "D:/dev/tmp/tree-lab/shots";
  return {
    name: "devshot",
    apply: "serve",
    configureServer(server) {
      server.middlewares.use("/api/devshot", (req, res) => {
        const parts = [];
        req.on("data", (c) => parts.push(c));
        req.on("end", () => {
          const { name, data } = JSON.parse(Buffer.concat(parts).toString("utf8"));
          mkdirSync(dir, { recursive: true });
          const file = join(dir, basename(name));
          writeFileSync(file, Buffer.from(data.split(",")[1], "base64"));
          res.setHeader("content-type", "application/json");
          res.end(JSON.stringify({ file }));
        });
      });
    },
  };
}

export default defineConfig({
  // ที่อยู่แบบสัมพัทธ์ เว็บที่สร้างแล้วจึงวางในโฟลเดอร์ย่อยแบบ github.io ได้
  base: "./",
  plugins: [
    // โค้ดทุกไฟล์ใช้นามสกุล .tsx เพราะ IDM ดัก .ts ไปโหลดเป็นวิดีโอ จึงต้องบอกว่าไฟล์ไหนเป็นหน้าจอจริง
    react({ include: /\/src\/(ui\/.+|App|main|useTree)\.tsx$/ }),
    tailwindcss(),
    devshot(),
  ],
  server: { port: 3910, strictPort: true, host: "127.0.0.1", watch: { ignored: ["**/engine/target/**"] } },
  worker: { format: "es" },
  build: { target: "es2023", chunkSizeWarningLimit: 1200 },
});
