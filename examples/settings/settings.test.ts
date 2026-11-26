import { expect, open, test } from "nsh/test";

test("the Rust screen saves settings and counts clicks", async () => {
  const app = await open(".");
  await app.press("Settings");
  await app.waitFor("Preferences");
  await app.press("Notifications");
  await app.press("Save");
  await app.waitFor("Notifications on");
  await app.press("Settings");
  await app.waitFor("Preferences");
  await app.press("role:button[Close]");
  expect(app.texts()).not.toContain("Preferences");
  await app.press("Add");
  await app.waitFor("Count: 1");
});
