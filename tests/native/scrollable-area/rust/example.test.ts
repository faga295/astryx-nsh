import { expect, test } from "nsh/test";
import { openExample } from "../../open-example";

test("the Rust Scrollable Area has the same labels and keyboard traversal", async () => {
  const app = await openExample();
  expect(app.accessibility("role:region[Workspace activity]")?.label).toBe("Workspace activity");
  expect(app.accessibility("role:group[Open files]")?.label).toBe("Open files");

  expect(app.layout("text:Changes reviewed")?.clipped).toBe(true);
  expect(app.layout("text:README.md")?.clipped).toBe(true);

  await app.keyboard.press("tab");
  await app.keyboard.press("tab");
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
