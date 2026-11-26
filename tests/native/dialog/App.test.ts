import { expect, test } from "nsh/test";
import { openExample } from "../open-example";

test("saving commits the draft and restores keyboard focus to Settings", async () => {
  const app = await openExample();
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
