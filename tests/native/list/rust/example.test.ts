import { expect, test } from "nsh/test";
import { openExample } from "../../open-example";

test("the Rust List labels its rows and skips the disabled row in keyboard traversal", async () => {
  const app = await openExample();
  const overview = "role:button[Overview]";
  const reports = "role:link[Reports]";

  expect(app.accessibility("role:list[Workspace]")?.name).toBe("Workspace");
  expect(app.accessibility(overview)?.description).toBe("Activity and recent files");
  expect(app.accessibility("role:button[Members]")?.disabled).toBe(true);
  expect(app.texts()).toContain("2.");
  expect(app.texts()).toContain("3.");

  await app.keyboard.press("tab");
  await app.keyboard.press("return");
  await app.waitFor("Opened: Overview (1)");
  await app.keyboard.press("tab");
  await app.keyboard.press("space");
  await app.waitFor("Opened: Reports (2)");
  expect(app.accessibility(reports)?.selected).toBe(true);
  expect(app.accessibility(overview)?.selected).toBe(false);
  await app.press(overview);
  await app.waitFor("Opened: Overview (3)");
});
