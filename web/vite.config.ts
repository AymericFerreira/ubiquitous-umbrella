import { defineConfig } from "vite";

export default defineConfig({
  // Relative addresses, so the page works in any folder of a site.
  base: "./",
  build: {
    target: "es2022",
    // The license of three.js must go with its code.
    license: { fileName: "licenses.md" },
    // three.js alone is larger than the usual limit of the warning.
    chunkSizeWarningLimit: 800,
  },
});
