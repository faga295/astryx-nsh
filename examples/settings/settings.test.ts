import { expect, open, test } from "nsh/test";

test("the Rust screen saves settings and counts clicks", async () => {
  const app = await open(".");
  await app.press("Settings");
  await app.waitFor("Preferences");
  await app.press("Notifications");
  await app.press("Save");
  await app.waitFor("Notifications on");
  await app.press("Add");
  await app.waitFor("Count: 1");
});

test("Rust Text preserves accessible content while clamping and expanding", async () => {
  const app = await open(".");
  const summary =
    "The agent reviewed the workspace, updated three files, and ran the checks. 它已完成检查。";
  const text = "id:summary";
  const clampedHeight = app.layout(text)?.height ?? 0;
  expect(clampedHeight).toBeGreaterThan(0);
  expect(app.accessibility(text)?.name).toBe(summary);

  await app.keyboard.press("tab");
  await app.keyboard.press("tab");
  await app.keyboard.press("tab");
  await app.keyboard.press("return");
  await app.waitFor("Show fewer lines");
  expect(app.layout(text)?.height ?? 0).toBeGreaterThan(clampedHeight);
  expect(app.texts()).toContain(summary);
});
