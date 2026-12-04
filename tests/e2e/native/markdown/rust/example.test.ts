import { expect, test } from "nsh/test";
import { openExample } from "../../open-example";

test("the Rust Markdown example reports links and updates its source", async () => {
  const app = await openExample({ clock: {} });
  await app.waitFor("Select a link to inspect its destination.");
  await app.waitFor("Workspace notes");
  await app.press("role:link[setup guide]");
  await app.waitFor("Selected link: https://example.com/setup");
  await app.press("Replay stream");
  expect(app.accessibility("role:button[Replay stream]")?.disabled).toBe(true);
  // The link also exists in the previous, fully rendered document.
  await app.waitUntil(() =>
    app.shows("role:link[setup guide]") && !app.shows("role:button[Copy code]")
  );
  await app.waitFor("Selected link: https://example.com/setup");
  await app.waitFor("role:button[Copy code]");
});
