import { open, test } from "nsh/test";
import { verifyEdgeFlip, verifyPopover } from "../../tests/popover";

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

test("Rust Popover anchors, dismisses and returns keyboard focus", async () => {
  await verifyPopover(await open("."), 3);
});

test("Rust Popover flips above its bottom-edge trigger", async () => {
  await verifyEdgeFlip(await open("."));
});
