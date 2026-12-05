import { expect, test } from "nsh/test";
import { openExample } from "../open-example";

test("Markdown exposes its text and lets the keyboard activate the link", async () => {
  const app = await openExample({ platform: "macos", clock: {} });
  await app.waitFor("Select a link to inspect its destination.");
  await app.waitFor("Workspace notes");
  expect(app.accessibility("role:header[Workspace notes]")?.level).toBe(1);
  expect(app.accessibility("role:link[setup guide]")?.name).toBe("setup guide");
  expect(app.accessibility("role:button[Copy code]")?.name).toBe("Copy code");

  await app.keyboard.press("tab");
  await app.keyboard.press("return");
  await app.waitFor("Selected link: https://example.com/setup");

  await app.press("Replay stream");
  expect(app.accessibility("role:button[Replay stream]")?.disabled).toBe(true);
  await app.waitFor("role:button[Copy code]", { state: "gone" });
  // The link also exists in the previous, fully rendered document.
  await app.waitUntil(() =>
    app.shows("role:link[setup guide]") && !app.shows("role:button[Copy code]")
  );
  await app.waitFor("Selected link: https://example.com/setup");
  await app.waitFor("role:button[Copy code]");
});
