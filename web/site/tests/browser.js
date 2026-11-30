import { onTestFinished } from "vitest";
import { page } from "vitest/browser";

export const siteUrl = new URL("/__docs__/", location.origin).href;

export async function openSite(path = "", { width = 1380, height = 900, scripts = true } = {}) {
  localStorage.removeItem("appearance");
  for (const key of Object.keys(sessionStorage)) {
    if (key.startsWith("editor-draft:")) sessionStorage.removeItem(key);
  }

  const frame = document.createElement("iframe");
  frame.dataset.testid = "documentation-site";
  frame.style.cssText = "position: fixed; inset: 0; border: 0; width: 100%; height: 100%";
  if (!scripts) frame.sandbox.add("allow-same-origin");
  onTestFinished(() => frame.remove());

  await page.viewport(width, height);
  const loaded = new Promise((resolve) => frame.addEventListener("load", resolve, { once: true }));
  frame.src = new URL(path, siteUrl).href;
  document.body.append(frame);
  await loaded;
  return { frame, site: page.frameLocator(page.getByTestId("documentation-site")) };
}

// Coordinate-only pointer actions use the outer browser viewport.
export function pagePoint(frame, x, y) {
  const runner = window.frameElement.getBoundingClientRect();
  const site = frame.getBoundingClientRect();
  return { x: runner.x + site.x + x, y: runner.y + site.y + y };
}
