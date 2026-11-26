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

test("the Rust resize example applies keyboard and pointer requests", async () => {
  const app = await open(".");
  const console = "role:adjustable[Console height]";
  await app.waitFor(console);
  await app.keyboard.press("tab");
  await app.keyboard.press("tab");
  await app.keyboard.press("tab");
  await app.keyboard.press("right");
  await app.waitFor("Sidebar: 130");
  await app.keyboard.press("tab");
  await app.keyboard.press("up");
  await app.waitFor("Console: 74");
  await app.drag(console, { x: 12, y: -80 });
  await app.waitFor("Console: 96");
});
