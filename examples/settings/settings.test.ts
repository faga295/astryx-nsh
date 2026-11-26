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

test("the Rust Stack builder preserves spacing and focus during layout changes", async () => {
  const app = await open(".");
  const change = "role:button[Change layout]";
  const save = "role:button[Save layout]";
  const rowFirst = app.layout(change);
  const rowSecond = app.layout(save);
  if (!rowFirst || !rowSecond) throw new Error("Stack buttons were not laid out");
  expect(rowSecond.x - (rowFirst.x + rowFirst.width)).toBe(6);
  expect(rowFirst.y - rowSecond.y).toBe(4);

  await app.keyboard.press("tab");
  await app.keyboard.press("tab");
  await app.keyboard.press("tab");
  await app.keyboard.press("return");
  await app.waitFor("Vertical layout");
  const columnFirst = app.layout(change);
  const columnSecond = app.layout(save);
  if (!columnFirst || !columnSecond) throw new Error("Stack buttons disappeared");
  expect(columnSecond.y - (columnFirst.y + columnFirst.height)).toBe(6);
  expect(columnSecond.x - columnFirst.x).toBe(23);

  await app.keyboard.press("return");
  await app.waitFor("Horizontal layout");
  await app.keyboard.press("tab");
  await app.keyboard.press("return");
  await app.waitFor("Layout saved");
});
