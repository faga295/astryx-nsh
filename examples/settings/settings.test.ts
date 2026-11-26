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

test("the Rust Banner discloses details and returns focus after dismissal", async () => {
  const app = await open(".");
  const details = "Running tasks will pause and resume after maintenance.";
  const showDetails = "role:button[Show details for Scheduled maintenance]";
  const hideDetails = "role:button[Hide details for Scheduled maintenance]";
  expect(app.texts()).not.toContain(details);
  expect(app.accessibility(showDetails)?.expanded).toBe(false);
  await app.press("Review schedule");
  await app.waitFor("Schedule reviewed");
  await app.press(showDetails);
  await app.waitFor(details);
  expect(app.accessibility(hideDetails)?.expanded).toBe(true);
  await app.press("role:button[Dismiss Scheduled maintenance]");
  expect(app.texts()).not.toContain("Scheduled maintenance");
  await app.keyboard.press("return");
  await app.waitFor("Scheduled maintenance");
  expect(app.texts()).not.toContain(details);
});
