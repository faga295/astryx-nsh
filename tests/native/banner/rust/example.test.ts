import { expect, test } from "nsh/test";
import { openExample } from "../../open-example";

test("the Rust Banner discloses details and returns focus after dismissal", async () => {
  const app = await openExample({ locale: "en-US", localeSettings: { languages: ["en-US"] } });
  const details = "Running tasks will pause and resume after maintenance.";
  const showDetails = "role:button[Show details for Scheduled maintenance]";
  const hideDetails = "role:button[Hide details for Scheduled maintenance]";
  expect(app.texts()).not.toContain(details);
  expect(app.accessibility(showDetails)?.expanded).toBe(false);
  await app.press("Review schedule");
  await app.waitFor("Schedule reviewed");
  await app.press(showDetails);
  await app.waitFor(details);
  expect(app.accessibility(hideDetails)?.expanded).toBe(true);
  await app.press("role:button[Dismiss Scheduled maintenance]");
  expect(app.texts()).not.toContain("Scheduled maintenance");
  await app.keyboard.press("return");
  await app.waitFor("Scheduled maintenance");
  expect(app.texts()).not.toContain(details);
});
