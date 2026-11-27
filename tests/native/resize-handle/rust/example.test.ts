import { expect, test } from "nsh/test";
import { openExample } from "../../open-example";

test("the Rust resize example applies keyboard and pointer requests", async () => {
  const app = await openExample();
  const console = "role:adjustable[Console height]";
  await app.waitFor(console);
  await app.keyboard.press("tab");
  await app.keyboard.press("right");
  await app.waitFor("Sidebar: 130");
  await app.keyboard.press("tab");
  await app.keyboard.press("up");
  await app.waitFor("Console: 74");
  await app.drag(console, { x: 12, y: -80 });
  await app.waitFor("Console: 96");
});
