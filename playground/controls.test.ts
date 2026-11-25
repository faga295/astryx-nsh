import { expect, open, test } from "nsh/test";

test("Button receives pointer and keyboard input", async () => {
  const app = await open("./Button.tsx");
  await app.keyboard.press("tab");
  await app.keyboard.press("return");
  await app.press("Add");
  expect(app.texts()).toContain("Count: 2");
});

test("a controlled checkbox accepts Space", async () => {
  const app = await open("./Checkbox.tsx");
  await app.keyboard.press("tab");
  await app.keyboard.press("space");
  expect(app.texts()).toContain("On");
});

test("saving commits the draft and restores keyboard focus to Settings", async () => {
  const app = await open("./Dialog.tsx");
  await app.keyboard.press("tab");
  await app.keyboard.press("return");
  await app.waitFor("Preferences");
  await app.press("Notifications");
  await app.press("Save");
  await app.waitFor("Notifications on");
  // Return must reopen it without another click or Tab.
  await app.keyboard.press("return");
  await app.waitFor("Preferences");
  await app.press("Notifications");
  await app.keyboard.press("escape");
  expect(app.texts()).not.toContain("Preferences");
  expect(app.texts()).toContain("Notifications on");
});

test("root colors follow appearance and a live brand override", async () => {
  const app = await open("./Theme.tsx");
  const style = () => app.viewStyle("role:button >> nth=0")?.backgroundColor;
  await app.setColorScheme("light");
  expect(style()).toBe("#1b1b1bff");
  await app.setColorScheme("dark");
  expect(style()).toBe("#f1f1f1ff");
  await app.press("Apply brand");
  expect(style()).toBe("#bbd9a9ff");
  await app.setColorScheme("light");
  expect(style()).toBe("#355538ff");
  await app.press("Restore Neutral");
  expect(style()).toBe("#1b1b1bff");
});
