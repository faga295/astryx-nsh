import { expect, test } from "nsh/test";
import { openExample } from "../open-example";

test("diff disclosure, independent end action and exact source copy", async () => {
  const app = await openExample({
    platform: "macos",
    locale: "en-US",
    localeSettings: { languages: ["en-US"] },
    clock: {},
  });
  const header = "role:button[labels.rs — rust diff]";
  await app.waitFor(header);
  await app.keyboard.press("tab");
  await app.keyboard.press("space");
  expect(app.accessibility(header)?.expanded).toBe(false);
  await app.press("Review");
  await app.waitFor("Reviewed");
  expect(app.accessibility(header)?.expanded).toBe(false);
  await app.press("role:button[Copy code]");
  await app.waitFor("Source copied");
  await app.waitFor("role:button[Copied]");
  expect(await app.clipboard()).toBe('@@ -41 +41 @@\n-let label = "旧";\n+let label = "新";\n');
  await app.press(header);
  expect(app.accessibility(header)?.expanded).toBe(true);
});
