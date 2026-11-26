import { expect, test } from "nsh/test";
import { openExample } from "../open-example";

test("Button receives pointer and keyboard input", async () => {
  const app = await openExample();
  await app.keyboard.press("tab");
  await app.keyboard.press("return");
  await app.press("Add");
  expect(app.texts()).toContain("Count: 2");
});

test("Button keeps its layout and focus while loading", async () => {
  const app = await openExample();
  const save = "role:button[Save]";
  const size = app.layout(save);
  for (let index = 0; index < 4; index += 1) {
    await app.keyboard.press("tab");
  }
  await app.keyboard.press("return");
  await app.waitFor("Saves: 1");
  expect(app.accessibility(save)?.busy).toBe(true);
  expect(app.layout(save)).toEqual(size);
  await app.keyboard.press("return");
  await app.press(save);
  expect(app.texts()).toContain("Saves: 1");
  await app.waitUntil(() => app.accessibility(save)?.busy === false);
  await app.keyboard.press("return");
  await app.waitFor("Saves: 2");
});

test("Button exposes icon-only and link names and skips disabled controls", async () => {
  const app = await openExample();
  const more = "role:button[More actions]";
  const unavailable = "role:button[Unavailable]";
  const box = app.layout(more);
  expect(box?.width).toBe(32);
  expect(box?.height).toBe(32);
  expect(app.accessibility(unavailable)?.disabled).toBe(true);

  await app.keyboard.press("tab");
  await app.keyboard.press("tab");
  await app.waitFor("Show more actions");
  await app.press("role:link[View documentation]");
  await app.waitFor("Open: /guide");

  const destructive = "role:button[Delete]";
  await app.setColorScheme("light");
  expect(app.viewStyle(destructive)?.backgroundColor).toBe("#ffc4beff");
  await app.setColorScheme("dark");
  expect(app.viewStyle(destructive)?.backgroundColor).toBe("#ff98903d");
});

test("an interruptible Button activates while busy", async () => {
  const app = await openExample();
  const restart = "role:button[Restart request]";
  await app.press(restart);
  await app.waitFor("Requests: 1");
  expect(app.accessibility(restart)?.busy).toBe(true);
  await app.press(restart);
  await app.waitFor("Requests: 2");
  await app.press("Finish request");
  expect(app.accessibility(restart)?.busy).toBe(false);
});
