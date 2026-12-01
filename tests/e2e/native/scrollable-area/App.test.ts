import { expect, test } from "nsh/test";
import { openExample } from "../open-example";

test("Scrollable Area takes keyboard focus only when content overflows", async () => {
  const app = await openExample();
  const activity = "role:region[Workspace activity]";
  const files = "role:group[Open files]";
  expect(app.accessibility(activity)?.label).toBe("Workspace activity");
  expect(app.accessibility(files)?.label).toBe("Open files");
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
