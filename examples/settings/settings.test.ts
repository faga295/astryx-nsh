import { expect, open, test } from "nsh/test";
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

test("the Rust Scrollable Area has the same labels and keyboard traversal", async () => {
  const app = await open(".");
  expect(app.accessibility("role:region[Workspace activity]")?.label).toBe("Workspace activity");
  expect(app.accessibility("role:group[Open files]")?.label).toBe("Open files");

  expect(app.layout("text:Changes reviewed")?.clipped).toBe(true);
  expect(app.layout("text:README.md")?.clipped).toBe(true);

  for (let i = 0; i < 4; i++) await app.keyboard.press("tab");
  await app.keyboard.press("space");
  expect(app.shows("Changes reviewed")).toBe(true);
  await app.keyboard.press("shift+tab");
  await app.keyboard.press("space");
  expect(app.shows("Changes reviewed")).toBe(false);

  await app.keyboard.press("tab");
  await app.keyboard.press("shift+tab");
  await app.keyboard.press("space");
  expect(app.shows("Changes reviewed")).toBe(true);
});

test("Rust Popover anchors, dismisses and returns keyboard focus", async () => {
  await verifyPopover(await open("."), 6);
});

test("Rust Popover flips above its bottom-edge trigger", async () => {
  await verifyEdgeFlip(await open("."));
});
