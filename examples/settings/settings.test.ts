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

test("the Rust resize example applies keyboard and pointer requests", async () => {
  const app = await open(".");
  const console = "role:adjustable[Console height]";
  await app.waitFor(console);
  for (let i = 0; i < 6; i++) await app.keyboard.press("tab");
  await app.keyboard.press("right");
  await app.waitFor("Sidebar: 130");
  await app.keyboard.press("tab");
  await app.keyboard.press("up");
  await app.waitFor("Console: 74");
  await app.drag(console, { x: 12, y: -80 });
  await app.waitFor("Console: 96");
});

test("Rust Popover anchors, dismisses and returns keyboard focus", async () => {
  await verifyPopover(await open("."), 12);
});

test("Rust Popover flips above its bottom-edge trigger", async () => {
  await verifyEdgeFlip(await open("."));
});

test("the Rust Banner discloses details and returns focus after dismissal", async () => {
  const app = await open(".", { locale: "en-US", localeSettings: { languages: ["en-US"] } });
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
