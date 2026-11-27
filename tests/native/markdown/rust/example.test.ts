import { test } from "nsh/test";
import { openExample } from "../../open-example";

test("the Rust Markdown example reports links and updates its source", async () => {
  const app = await openExample();
  await app.waitFor("Workspace notes");
  await app.press("role:link[setup guide]");
  await app.waitFor("Selected link: https://example.com/setup");
  await app.press("Preview streaming");
  await app.waitFor("Receiving results");
});
