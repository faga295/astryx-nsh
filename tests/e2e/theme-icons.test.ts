import { expect, open, test } from "nsh/test";

test("Theme icons override Icon and native icon slots across the subtree", async () => {
  const app = await open("./fixtures/ThemeIcons.tsx", { platform: "macos" });
  await app.waitFor("CUSTOM-SEARCH-md");
  await app.waitFor("CUSTOM-SEARCH-sm");
  await app.waitFor("CUSTOM-INFO");
  await app.waitFor("role:image[Plain search]");

  await app.press("role:button[Toggle theme]");
  await app.waitFor("Notice");
  expect(app.shows("CUSTOM-SEARCH-md")).toBe(false);
  expect(app.shows("CUSTOM-SEARCH-sm")).toBe(false);
  expect(app.shows("CUSTOM-INFO")).toBe(false);

  await app.press("role:button[Toggle theme]");
  await app.waitFor("CUSTOM-SEARCH-md");
  await app.waitFor("CUSTOM-INFO");
});
