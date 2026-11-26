import react from "@astrojs/react";
import tailwindcss from "@tailwindcss/vite";
import { defineConfig } from "astro/config";

export default defineConfig({
  publicDir: process.env.ASTRYX_SITE_PUBLIC_DIR ?? "../../.local/site-public",
  outDir: "../../dist",
  trailingSlash: "always",
  build: { assetsPrefix: "." },
  devToolbar: { enabled: false },
  integrations: [react()],
  vite: { plugins: [tailwindcss()] },
});
