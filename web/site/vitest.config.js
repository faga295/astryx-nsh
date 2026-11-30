import { fileURLToPath } from "node:url";
import { playwright } from "@vitest/browser-playwright";
import { defineConfig } from "vitest/config";

const site = new URL(process.env.SITE_URL ?? "http://127.0.0.1:4173/");

export default defineConfig({
  server: {
    fs: { allow: [fileURLToPath(new URL("../../", import.meta.url))] },
    proxy: {
      // The site iframe shares Vitest's origin so expect.element can inspect its DOM.
      "/__docs__/": {
        target: site.origin,
        changeOrigin: true,
        rewrite: (path) => path.replace("/__docs__/", `${site.pathname.replace(/\/+$/, "")}/`),
      },
    },
  },
  test: {
    attachmentsDir: "node_modules/.cache/vitest/attachments",
    include: ["tests/**/*.test.js"],
    testTimeout: 120_000,
    maxWorkers: 2,
    expect: { poll: { timeout: 5000 } },
    browser: {
      enabled: true,
      headless: true,
      viewport: { width: 1380, height: 900 },
      commands: {
        // Vitest 5.1's snapshot matcher only accepts elements from its own frame.
        ariaSnapshot: ({ iframe }, locator) => iframe.locator(locator.selector).ariaSnapshot(),
      },
      provider: playwright({
        actionTimeout: 10_000,
        launchOptions: { executablePath: process.env.CHROMIUM || undefined },
        contextOptions: {
          locale: "en-US",
          colorScheme: "light",
          permissions: ["clipboard-read", "clipboard-write"],
          viewport: { width: 1380, height: 1024 },
        },
      }),
      instances: [{ browser: "chromium" }],
    },
  },
});
