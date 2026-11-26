import { expect, open, test } from "nsh/test";

test("Button receives pointer and keyboard input", async () => {
  const app = await open("./Button.tsx");
  await app.keyboard.press("tab");
  await app.keyboard.press("return");
  await app.press("Add");
  expect(app.texts()).toContain("Count: 2");
});

test("Button keeps its layout and focus while loading", async () => {
  const app = await open("./Button.tsx");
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
  const app = await open("./Button.tsx");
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
  const app = await open("./Button.tsx");
  const restart = "role:button[Restart request]";
  await app.press(restart);
  await app.waitFor("Requests: 1");
  expect(app.accessibility(restart)?.busy).toBe(true);
  await app.press(restart);
  await app.waitFor("Requests: 2");
  await app.press("Finish request");
  expect(app.accessibility(restart)?.busy).toBe(false);
});

test("a controlled checkbox accepts Space", async () => {
  const app = await open("./CheckboxInput.tsx");
  await app.keyboard.press("tab");
  await app.keyboard.press("space");
  expect(app.texts()).toContain("On");
});

test("a compact mixed checkbox requests checked on Space", async () => {
  const app = await open("./CheckboxInput.tsx");
  const selectAll = "role:checkbox[Select all files]";
  expect(app.accessibility(selectAll)?.checked).toBe("mixed");
  expect(app.layout(selectAll)?.height).toBe(20);
  expect(app.layout("role:checkbox[Notifications]")?.height).toBe(24);
  await app.keyboard.press("tab");
  await app.keyboard.press("tab");
  await app.keyboard.press("space");
  expect(app.accessibility(selectAll)?.checked).toBe("true");
  await app.press(selectAll);
  expect(app.accessibility(selectAll)?.checked).toBe("false");
  expect(app.accessibility("role:checkbox[Required by your organization]")?.disabled).toBe(true);
});

test("a checkbox runs uncancelled actions in order and restores the controlled value", async () => {
  const app = await open("./fixtures/CheckboxInputEvents.tsx");
  const choice = "role:checkbox[Update selection]";
  const checked = () => app.accessibility(choice)?.checked;
  const busy = () => app.accessibility(choice)?.busy;
  await app.keyboard.press("tab");
  await app.keyboard.press("return");
  expect(checked()).toBe("mixed");
  await app.keyboard.press("space");
  await app.waitFor("Events: change true, action true");
  expect(checked()).toBe("true");
  expect(busy()).toBe(true);
  await app.keyboard.press("space");
  expect(app.texts()).toContain("Events: change true, action true");
  await app.press("Finish action");
  await app.waitUntil(() => busy() === false);
  expect(checked()).toBe("true");

  await app.press("Keep mixed");
  await app.press(choice);
  await app.waitUntil(() => busy() === true);
  await app.press("Finish action");
  await app.waitUntil(() => busy() === false);
  expect(checked()).toBe("mixed");

  await app.press("Cancel action");
  await app.press(choice);
  await app.waitFor("Events: change true, action true, change true, action true, change true");
  expect(busy()).toBe(false);
  expect(checked()).toBe("mixed");

  await app.press("Reject action");
  await app.press(choice);
  await app.waitUntil(() => busy() === true);
  await app.press("Finish action");
  await app.waitUntil(() => busy() === false);
  expect(checked()).toBe("mixed");
  await app.press(choice);
  await app.waitUntil(() => busy() === true);
  await app.press("Finish action");
  await app.waitUntil(() => busy() === false);
});

test("a checkbox stays busy when the app applies the value before saving", async () => {
  const app = await open("./fixtures/CheckboxInputEvents.tsx");
  const choice = "role:checkbox[Update selection]";
  await app.press("Apply before saving");
  await app.press(choice);
  await app.waitFor("Events: change true, action true");
  expect(app.accessibility(choice)?.checked).toBe("true");
  expect(app.accessibility(choice)?.busy).toBe(true);

  await app.press("Finish action");
  await app.waitUntil(() => app.accessibility(choice)?.busy === false);
  expect(app.accessibility(choice)?.checked).toBe("true");
});

test("checkbox names and supporting text survive hidden labels and inert values", async () => {
  const app = await open("./fixtures/CheckboxInputEvents.tsx");
  const inert = "role:checkbox[Unchanged selection]";
  await app.press(inert);
  expect(app.accessibility(inert)?.checked).toBe("mixed");
  expect(app.accessibility(inert)?.disabled).toBe(false);
  expect(app.accessibility("role:checkbox[Hidden selection]")?.description).toBe("Hidden help");
  const loading = "role:checkbox[Loading selection]";
  const readonly = "role:checkbox[Read-only selection]";
  expect(app.accessibility(loading)?.busy).toBe(true);
  await app.press(loading);
  await app.press(readonly);
  expect(app.accessibility(loading)?.checked).toBe("mixed");
  expect(app.accessibility(readonly)?.checked).toBe("mixed");
  expect(app.texts().some((value) => value.includes("unexpected"))).toBe(false);
  expect(app.accessibility("role:checkbox[Invalid selection]")?.description)
    .toContain("Choose an option.");
});

test("a custom checkbox supports focus, extra descriptions and rem widths", async () => {
  const app = await open("./fixtures/CheckboxInputCustomization.tsx");
  const choice = "role:checkbox[Custom selection]";
  const original = app.layout(choice);
  expect(original?.width).toBe(app.layout("id:reference-width")?.width);
  expect(original?.height).toBe(56);
  expect(app.accessibility(choice)?.description).toBe(
    "Selection applies to this workspace.\nChoose a backup folder.\nSome folders are unavailable.",
  );

  await app.keyboard.press("tab");
  await app.waitFor("Focus: focus");
  await app.keyboard.press("space");
  expect(app.accessibility(choice)?.checked).toBe("true");
  await app.waitFor("Yes");
  await app.keyboard.press("tab");
  await app.waitFor("Focus: focus, blur");
  await app.keyboard.press("return");
  expect(app.accessibility(choice)?.busy).toBe(true);
  expect(app.layout(choice)).toEqual(original);
  await app.keyboard.press("return");
  expect(app.accessibility(choice)?.busy).toBe(false);
  await app.press("Use default indicator");
  expect(app.layout(choice)?.height).toBe(40);
  expect(app.accessibility(choice)?.checked).toBe("true");
});

test("saving commits the draft and restores keyboard focus to Settings", async () => {
  const app = await open("./Dialog.tsx");
  await app.keyboard.press("tab");
  await app.keyboard.press("return");
  await app.waitFor("Preferences");
  await app.press("Notifications");
  await app.press("Save");
  await app.waitFor("Notifications on");
  // Return must reopen it without another click or Tab.
  await app.keyboard.press("return");
  await app.waitFor("Preferences");
  await app.press("Notifications");
  await app.keyboard.press("escape");
  expect(app.texts()).not.toContain("Preferences");
  expect(app.texts()).toContain("Notifications on");
  await app.keyboard.press("return");
  await app.waitFor("Preferences");
  await app.press("id:astryx-dialog-backdrop", { position: { x: 4, y: 4 } });
  expect(app.texts()).not.toContain("Preferences");
});

test("root colors follow appearance and a live brand override", async () => {
  const app = await open("./Theme.tsx");
  const style = () => app.viewStyle("role:button >> nth=0")?.backgroundColor;
  await app.setColorScheme("light");
  expect(style()).toBe("#1b1b1bff");
  await app.setColorScheme("dark");
  expect(style()).toBe("#f1f1f1ff");
  await app.press("Apply brand");
  expect(style()).toBe("#bbd9a9ff");
  await app.setColorScheme("light");
  expect(style()).toBe("#355538ff");
  await app.press("Restore Neutral");
  expect(style()).toBe("#1b1b1bff");
});
