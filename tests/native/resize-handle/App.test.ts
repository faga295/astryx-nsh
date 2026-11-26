import { expect, test } from "nsh/test";
import { openExample } from "../open-example";

test("Resize Handle keeps keyboard focus and clamps drag requests", async () => {
  const app = await openExample();
  const sidebar = "role:adjustable[Sidebar width]";
  expect(app.layout(sidebar)?.width).toBe(16);
  await app.keyboard.press("tab");
  await app.keyboard.press("right");
  await app.waitFor("Sidebar: 130");
  await app.keyboard.press("shift+right");
  await app.waitFor("Sidebar: 180");
  await app.keyboard.press("home");
  await app.waitFor("Sidebar: 80");
  await app.keyboard.press("tab");
  await app.keyboard.press("up");
  await app.waitFor("Console: 74");
  await app.keyboard.press("end");
  await app.waitFor("Console: 96");
  await app.drag(sidebar, { x: 45, y: 12 });
  await app.waitFor("Sidebar: 125");
  await app.drag(sidebar, { x: -120 });
  await app.waitFor("Sidebar: 80");
});
