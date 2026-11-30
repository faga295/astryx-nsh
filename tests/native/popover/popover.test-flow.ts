import { expect, type App } from "nsh/test";

export async function verifyPopover(app: App, triggerTabs: number) {
  const trigger = "role:button[Filters]";
  const panel = "role:dialog[Project filters]";
  expect(app.accessibility(trigger)?.expanded).toBe(false);
  for (let index = 0; index < triggerTabs; index += 1) {
    await app.keyboard.press("tab");
  }
  await app.keyboard.press("return");
  await app.waitFor(panel);
  expect(app.accessibility(trigger)?.expanded).toBe(true);
  const anchor = app.layout(trigger);
  const popup = app.layout(panel);
  if (!anchor || !popup) throw new Error("Expected both the trigger and panel to be laid out");
  expect(Math.abs(popup.x - anchor.x)).toBeLessThan(2);
  expect(Math.abs(popup.y - anchor.y - anchor.height - 6)).toBeLessThan(2);

  await app.keyboard.press("tab");
  await app.keyboard.press("space");
  await app.waitFor("Showing all projects");
  await app.keyboard.press("escape");
  expect(app.shows(panel)).toBe(false);
  expect(app.accessibility(trigger)?.expanded).toBe(false);

  await app.keyboard.press("space");
  await app.waitFor(panel);
  await app.press("role:button[Done]");
  expect(app.shows(panel)).toBe(false);
  await app.keyboard.press("return");
  await app.waitFor(panel);

  await app.press("role:button[Refresh]");
  await app.waitFor("Refreshes: 1");
  expect(app.shows(panel)).toBe(false);
}

export async function verifyEdgeFlip(app: App) {
  const trigger = "role:button[Details]";
  const panel = "role:dialog[View details]";
  const anchor = app.layout(trigger);
  await app.press(trigger);
  await app.waitFor(panel);
  const popup = app.layout(panel);
  if (!anchor || !popup) throw new Error("Expected both the trigger and panel to be laid out");
  expect(Math.abs(popup.y + popup.height + 6 - anchor.y)).toBeLessThan(2);
  expect(Math.abs(popup.x + popup.width - anchor.x - anchor.width)).toBeLessThan(2);
  await app.keyboard.press("escape");
  expect(app.shows(panel)).toBe(false);
}
