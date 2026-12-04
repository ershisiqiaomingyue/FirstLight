import react from "@vitejs/plugin-react";
import { defineConfig } from "vite";

export default defineConfig({
  plugins: [react()],
  clearScreen: false,
  cacheDir: ".cache/vite",
  server: {
    port: 1470,
    strictPort: true,
    host: "127.0.0.1",
    watch: {
      // tmp/ 只放 Orca 参考检出，不参与构建。Vite 默认递归监听整个项目根目录，
      // 且不读 .gitignore，不忽略会让外部工具写 tmp 时触发整页刷新。
      ignored: ["**/tmp/**"],
    },
  },
  envPrefix: ["VITE_", "TAURI_"],
  optimizeDeps: {
    // 参考实现和临时探针 HTML 不属于应用入口，避免 Vite 扫描 tmp/ 下的整棵仓库。
    entries: ["index.html"],
  },
  build: {
    target: "es2022",
    sourcemap: false,
  },
});
