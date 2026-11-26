import { expect, open, test } from "nsh/test";

test("Scrollable Area takes keyboard focus only when content overflows", async () => {
  const app = await open("./ScrollableArea.tsx");
  const activity = "role:region[Workspace activity]";
  const files = "role:group[Open files]";
  expect(app.accessibility(activity)?.label).toBe("Workspace activity");
  expect(app.accessibility(files)?.label).toBe("Open files");
  expect(app.layout("text:Changes reviewed")?.clipped).toBe(true);
  expect(app.layout("text:README.md")?.clipped).toBe(true);

  await app.keyboard.press("tab");
  await app.keyboard.press("tab");
  await app.keyboard.press("space");
  expect(app.shows("Changes reviewed")).toBe(true);
  await app.keyboard.press("shift+tab");
  await app.keyboard.press("space");
  expect(app.shows("Changes reviewed")).toBe(false);

  await app.keyboard.press("tab");
  await app.keyboard.press("shift+tab");
  await app.keyboard.press("space");
  expect(app.shows("Changes reviewed")).toBe(true);
});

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
  const app = await open("./Checkbox.tsx");
  await app.keyboard.press("tab");
  await app.keyboard.press("space");
  expect(app.texts()).toContain("On");
});

test("EmptyState keeps its actions in tab order across layout changes", async () => {
  const app = await open("./EmptyState.tsx");
  await app.waitFor("No matching projects");
  await app.keyboard.press("tab");
  await app.keyboard.press("space");
  await app.waitFor("还没有项目");
  await app.keyboard.press("tab");
  await app.keyboard.press("return");
  await app.waitFor("No matching projects");
});

test("Resize Handle keeps keyboard focus and clamps drag requests", async () => {
  const app = await open("./ResizeHandle.tsx");
  const sidebar = "role:adjustable[Sidebar width]";
  expect(app.layout(sidebar)?.width).toBe(16);
  await app.keyboard.press("tab");
  await app.keyboard.press("right");
  await app.waitFor("Sidebar: 130");
  await app.keyboard.press("shift+right");
  await app.waitFor("Sidebar: 180");
  await app.keyboard.press("home");
  await app.waitFor("Sidebar: 80");
  await app.keyboard.press("tab");
  await app.keyboard.press("up");
  await app.waitFor("Console: 74");
  await app.keyboard.press("end");
  await app.waitFor("Console: 96");
  await app.drag(sidebar, { x: 45, y: 12 });
  await app.waitFor("Sidebar: 125");
  await app.drag(sidebar, { x: -120 });
  await app.waitFor("Sidebar: 80");
});

test("a compact mixed checkbox requests checked on Space", async () => {
  const app = await open("./Checkbox.tsx");
  const selectAll = "role:checkbox[Select all files]";
  expect(app.accessibility(selectAll)?.checked).toBe("mixed");
  expect(app.layout(selectAll)?.height).toBe(28);
  expect(app.layout("role:checkbox[Notifications]")?.height).toBe(32);
  await app.keyboard.press("tab");
  await app.keyboard.press("tab");
  await app.keyboard.press("space");
  expect(app.accessibility(selectAll)?.checked).toBe("true");
  await app.press(selectAll);
  expect(app.accessibility(selectAll)?.checked).toBe("false");
  expect(app.accessibility("role:checkbox[Required by your organization]")?.disabled).toBe(true);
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
