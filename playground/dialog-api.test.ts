import { expect, open, test } from "nsh/test";

test("Dialog uses spacing steps and renders the header close control while a handler exists", async () => {
  const app = await open("./fixtures/DialogApi.tsx");
  await app.setViewport(800, 640);
  await app.press("Open controlled");
  await app.waitFor("Controlled title");
  expect(app.layout("role:header[Controlled title]")?.x).toBe(216);
  expect(app.accessibility("role:button[Close]")).toBe(null);

  await app.press("Toggle close control");
  await app.press("role:button[Close]");
  await app.waitFor("Header requests: 1");
  expect(app.texts()).toContain("Controlled title");
  await app.press("Toggle close control");
  expect(app.accessibility("role:button[Close]")).toBe(null);
  await app.keyboard.press("escape");
  expect(app.texts()).not.toContain("Controlled title");
});

test("imperative Dialog opens, replaces content and options, hides, and reopens", async () => {
  const app = await open("./fixtures/DialogApi.tsx");
  await app.setViewport(800, 640);
  expect(app.texts()).toContain("Imperative closed");
  await app.press("Open imperative");
  await app.waitFor("Imperative open");
  await app.waitFor("First content");
  const title = "role:header[Imperative title]";
  expect(app.layout(title)?.x).toBe(216);

  await app.press("Replace content");
  await app.waitFor("Replacement content");
  expect(app.layout(title)?.x).toBe(206);
  expect(app.texts()).not.toContain("First content");
  await app.press("role:button[Close]");
  await app.waitFor("Imperative closed");

  await app.press("Open imperative");
  await app.waitFor("First content");
  expect(app.layout(title)?.x).toBe(206);
  await app.press("Hide from action");
  await app.waitFor("Imperative closed");

  await app.press("Open imperative");
  await app.waitFor("Imperative open");
  await app.keyboard.press("escape");
  await app.waitFor("Imperative closed");
});
