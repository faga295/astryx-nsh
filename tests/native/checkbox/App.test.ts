import { expect, test } from "nsh/test";
import { openExample } from "../open-example";

test("a controlled checkbox accepts Space", async () => {
  const app = await openExample();
  await app.keyboard.press("tab");
  await app.keyboard.press("space");
  expect(app.texts()).toContain("On");
});

test("a compact mixed checkbox requests checked on Space", async () => {
  const app = await openExample();
  const selectAll = "role:checkbox[Select all files]";
  expect(app.accessibility(selectAll)?.checked).toBe("mixed");
  expect(app.layout(selectAll)?.height).toBe(28);
  expect(app.layout("role:checkbox[Notifications]")?.height).toBe(32);
  await app.keyboard.press("tab");
  await app.keyboard.press("tab");
  await app.keyboard.press("space");
  expect(app.accessibility(selectAll)?.checked).toBe("true");
  await app.press(selectAll);
  expect(app.accessibility(selectAll)?.checked).toBe("false");
  expect(app.accessibility("role:checkbox[Required by your organization]")?.disabled).toBe(true);
});
