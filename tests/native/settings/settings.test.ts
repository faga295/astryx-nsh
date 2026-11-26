import { test } from "nsh/test";
import { openExample } from "../open-example";

test("the Rust screen saves settings and counts clicks", async () => {
  const app = await openExample();
  await app.press("Settings");
  await app.waitFor("Preferences");
  await app.press("Notifications");
  await app.press("Save");
  await app.waitFor("Notifications on");
  await app.press("Add");
  await app.waitFor("Count: 1");
});
