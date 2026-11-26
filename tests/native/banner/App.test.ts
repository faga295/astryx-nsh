import { expect, test } from "nsh/test";
import { openExample } from "../open-example";

test("Banner actions, disclosure, and dismissal work from the keyboard", async () => {
  const app = await openExample({
    platform: "macos",
    locale: "en-US",
    localeSettings: { languages: ["en-US"] },
  });
  const details = "Running tasks will pause and resume after maintenance.";
  const showDetails = "role:button[Show details for Scheduled maintenance]";
  const hideDetails = "role:button[Hide details for Scheduled maintenance]";
  expect(app.texts()).not.toContain(details);
  expect(app.accessibility(showDetails)?.expanded).toBe(false);

  await app.keyboard.press("tab"); // Notice toggle.
  await app.keyboard.press("tab"); // Review schedule.
  await app.keyboard.press("return");
  await app.waitFor("Schedule reviewed");
  await app.keyboard.press("tab"); // Disclosure.
  await app.keyboard.press("space");
  await app.waitFor(details);
  expect(app.accessibility(hideDetails)?.expanded).toBe(true);
  await app.keyboard.press("return");
  expect(app.texts()).not.toContain(details);
  expect(app.accessibility(showDetails)?.expanded).toBe(false);
  await app.keyboard.press("tab"); // Dismiss.
  await app.keyboard.press("space");
  expect(app.texts()).not.toContain("Scheduled maintenance");
  await app.keyboard.press("return"); // Focus returned to the notice toggle.
  await app.waitFor("Scheduled maintenance");
  expect(app.texts()).not.toContain(details);
  expect(app.texts()).toContain("Check your network connection, then reconnect.");
});
