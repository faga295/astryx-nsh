import { expect, test } from "nsh/test";
import { openExample } from "../open-example";

test("root colors follow appearance and a live brand override", async () => {
  const app = await openExample();
  const style = () => app.viewStyle("role:button >> nth=0")?.backgroundColor;
  await app.setColorScheme("light");
  expect(style()).toBe("#1b1b1bff");
  await app.setColorScheme("dark");
  expect(style()).toBe("#f1f1f1ff");
  await app.press("Apply brand");
  expect(style()).toBe("#bbd9a9ff");
  await app.setColorScheme("light");
  expect(style()).toBe("#355538ff");
  await app.press("Restore Neutral");
  expect(style()).toBe("#1b1b1bff");
});
