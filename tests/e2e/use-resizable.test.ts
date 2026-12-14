import { expect, open, test } from "nsh/test";

test("useResizable TSX hook handles snaps, drag collapse, expand, and keyboard steps", async () => {
  const app = await open("./fixtures/UseResizable.tsx", { platform: "linux" });
  await app.waitFor("240px wide");
  await app.waitFor("role:adjustable[Resize sidebar]");

  // Pointer drag +36pt (240 -> 276) snaps to 280.
  await app.drag("role:adjustable[Resize sidebar]", { x: 36, y: 0 });
  await app.waitFor("280px wide");

  // Pointer drag past collapse threshold collapses sidebar and reveals Expand button.
  await app.drag("role:adjustable[Resize sidebar]", { x: -210, y: 0 });
  await app.waitFor("0px wide");
  await app.waitFor("role:button[Expand sidebar]");

  // expand() restores the pre-drag expanded size (280px).
  await app.press("role:button[Expand sidebar]");
  await app.waitFor("280px wide");
  expect(app.shows("role:button[Expand sidebar]")).toBe(false);

  // Keyboard navigation steps through snap points (280 -> 200) and bounds (Home -> 160).
  await app.keyboard.press("tab");
  await app.keyboard.press("left");
  await app.waitFor("200px wide");
  await app.keyboard.press("home");
  await app.waitFor("160px wide");
});

test("imperative AlertDialog modal ignores Escape and closes on explicit Cancel", async () => {
  const app = await open("./fixtures/UseResizable.tsx", { platform: "macos" });
  await app.waitFor("role:button[Open alert]");
  await app.press("role:button[Open alert]");
  await app.waitFor("role:alertdialog[Delete item?]");

  // Pressing Escape must not dismiss the modal AlertDialog.
  await app.keyboard.press("escape");
  expect(app.shows("role:alertdialog[Delete item?]")).toBe(true);

  // Explicit Cancel dismisses the modal AlertDialog.
  await app.press("role:button[Cancel]");
  expect(app.shows("role:alertdialog[Delete item?]")).toBe(false);
});
