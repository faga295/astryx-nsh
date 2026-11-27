import { expect, test } from "nsh/test";
import { openExample } from "../open-example";

test("Markdown exposes its text and lets the keyboard activate the link", async () => {
  const app = await openExample({ platform: "macos" });
  await app.waitFor("Workspace notes");
  expect(app.accessibility("role:header[Workspace notes]")?.level).toBe(1);
  expect(app.accessibility("role:link[setup guide]")?.name).toBe("setup guide");
  expect(app.accessibility("role:button[Copy code]")?.name).toBe("Copy code");

  await app.keyboard.press("tab");
  await app.keyboard.press("return");
  await app.waitFor("Selected link: https://example.com/setup");

  await app.press("Preview streaming");
  await app.waitFor("Receiving results");
  await app.press("Reset notes");
  expect(app.texts()).not.toContain("Receiving results");
});
