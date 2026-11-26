import { open, test } from "nsh/test";

test("the Rust EmptyState keeps action order when switching to compact", async () => {
  const app = await open(".");
  await app.waitFor("No matching projects");
  await app.keyboard.press("tab");
  await app.keyboard.press("space");
  await app.waitFor("还没有项目");
  await app.keyboard.press("tab");
  await app.keyboard.press("return");
  await app.waitFor("No matching projects");
});
