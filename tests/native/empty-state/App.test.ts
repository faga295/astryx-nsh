import { expect, test } from "nsh/test";
import { openExample } from "../open-example";

test("EmptyState keeps its actions in tab order across layout changes", async () => {
  const app = await openExample();
  await app.waitFor("No matching projects");
  await app.keyboard.press("tab");
  await app.keyboard.press("space");
  await app.waitFor("还没有项目");
  await app.keyboard.press("tab");
  await app.keyboard.press("return");
  await app.waitFor("No matching projects");
});
