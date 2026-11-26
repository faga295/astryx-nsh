import { open, test } from "nsh/test";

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

test("the Rust Markdown example reports links and updates its source", async () => {
  const app = await open(".");
  await app.waitFor("Workspace notes");
  await app.press("role:link[setup guide]");
  await app.waitFor("Selected link: https://example.com/setup");
  await app.press("Preview streaming");
  await app.waitFor("Receiving results");
});
