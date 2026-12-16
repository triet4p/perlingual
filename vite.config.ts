import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";

// Fixed port: the Tauri dev URL must match the Vite dev server exactly.
export default defineConfig({
  plugins: [react()],
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
  },
});
