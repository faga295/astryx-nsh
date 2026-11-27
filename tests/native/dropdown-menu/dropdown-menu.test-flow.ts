import { expect, type App } from "nsh/test";

export async function verifyDropdownMenu(app: App) {
  const trigger = "role:button[Project actions]";
  const rename = "role:menuitem[Rename]";
  expect(app.accessibility(trigger)?.expanded).toBe(false);
  await app.keyboard.press("tab");
  await app.keyboard.press("tab");
  await app.keyboard.press("return");
  await app.waitFor(rename);
  expect(app.accessibility(trigger)?.expanded).toBe(true);
  const anchor = app.layout(trigger);
  const row = app.layout(rename);
  if (!anchor || !row) throw new Error("Expected the trigger and menu row to be laid out");
  expect(row.y).toBeGreaterThan(anchor.y + anchor.height);
  expect(app.accessibility("role:menuitem[Duplicate]")?.disabled).toBe(true);

  await app.keyboard.press("down");
  await app.keyboard.press("right");
  await app.waitFor("role:menuitem[Copy link]");
  await app.keyboard.press("return");
  await app.waitFor("Actions: 1");
  expect(app.shows(rename)).toBe(false);

  await app.keyboard.press("up");
  await app.waitFor(rename);
  await app.keyboard.press("up");
  await app.keyboard.press("space");
  await app.waitFor("Showing all projects");
  const checked = app.accessibility("role:menuitemcheckbox[Show archived]");
  expect(checked?.checked).toBe("true");
  await app.keyboard.press("escape");
  expect(app.shows(rename)).toBe(false);

  await app.keyboard.press("return");
  await app.waitFor(rename);
  await app.keyboard.press("tab");
  expect(app.shows(rename)).toBe(false);
  // The pinned macOS host returns focus to the trigger as it removes the popup.
  await app.keyboard.press("return");
  await app.waitFor(rename);
  await app.keyboard.press("escape");
  await app.keyboard.press("tab");
  await app.keyboard.press("return");
  await app.waitFor("Actions: 2");
  expect(app.texts().filter((text) => text === "Refresh").length).toBe(2);
}
