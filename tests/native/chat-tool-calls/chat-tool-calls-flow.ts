import { expect, type App } from "nsh/test";

export async function verifyChatToolCalls(app: App) {
  const closed = "2 tool calls · Load preview · docs/index.html · Failed · Preview unavailable";
  const openGroup = "2 tool calls";
  const result = "Read file · README.md · Complete · 80 ms";
  const detail = "Found the local setup instructions.";

  await app.type("Message", "Review README");
  await app.submit("Message");
  await app.waitFor("Assistant: README reviewed. Preview unavailable.");
  expect(app.texts()).toContain("You: Review README");
  expect(app.accessibility(closed)?.expanded).toBe(false);
  expect(app.accessibility(result)).toBeNull();

  await app.press(closed);
  expect(app.accessibility(openGroup)?.expanded).toBe(true);
  expect(app.accessibility(result)?.expanded).toBe(false);
  expect(app.texts()).not.toContain(detail);
  await app.press(result);
  expect(app.accessibility(result)?.expanded).toBe(true);
  expect(app.texts()).toContain(detail);

  await app.press(openGroup);
  expect(app.accessibility(closed)?.expanded).toBe(false);
  expect(app.accessibility(result)).toBeNull();
  expect(app.texts()).not.toContain(detail);
}
