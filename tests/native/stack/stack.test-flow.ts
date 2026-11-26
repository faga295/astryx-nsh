import { expect } from "nsh/test";
import type { openExample } from "../open-example";

export async function verifyStack(app: Awaited<ReturnType<typeof openExample>>) {
  for (const viewport of ["Stack", "Item"]) {
    expect(app.layout(`text:${viewport} viewport start`)?.clipped).toBe(false);
    expect(app.layout(`role:button[${viewport} viewport end]`)?.clipped).toBe(true);
  }

  const change = "role:button[Change layout]";
  const save = "role:button[Save layout]";
  const rowFirst = app.layout(change);
  const rowSecond = app.layout(save);
  if (!rowFirst || !rowSecond) throw new Error("Stack buttons were not laid out");
  expect(rowSecond.x - (rowFirst.x + rowFirst.width)).toBe(6);
  expect(rowFirst.y - rowSecond.y).toBe(4);

  await app.keyboard.press("tab");
  await app.keyboard.press("return");
  await app.waitFor("Vertical layout");
  const columnFirst = app.layout(change);
  const columnSecond = app.layout(save);
  if (!columnFirst || !columnSecond) throw new Error("Stack buttons disappeared");
  expect(columnSecond.y - (columnFirst.y + columnFirst.height)).toBe(6);
  expect(columnSecond.x - columnFirst.x).toBe(23);

  await app.keyboard.press("return");
  await app.waitFor("Horizontal layout");
  await app.keyboard.press("tab");
  await app.keyboard.press("return");
  await app.waitFor("Layout saved");
  await app.keyboard.press("shift+tab");
  await app.keyboard.press("return");
  await app.waitFor("Vertical layout");
}

export async function verifyScrolling(app: Awaited<ReturnType<typeof openExample>>) {
  const ends = ["Stack viewport end", "Item viewport end", "Horizontal end"];
  const viewports = ["Vertical viewport", "Item viewport", "Horizontal viewport"];
  for (const viewport of viewports) {
    expect(app.accessibility(`role:group[${viewport}]`)?.label).toBe(viewport);
  }

  // The two layout buttons and the toggle precede the viewports.
  for (let index = 0; index < 3; index += 1) {
    await app.keyboard.press("tab");
  }
  await app.keyboard.press("return");
  for (const viewport of viewports) {
    expect(app.shows(`role:group[${viewport}]`)).toBe(false);
  }
  await app.keyboard.press("return");
  for (const viewport of viewports) {
    expect(app.accessibility(`role:group[${viewport}]`)?.label).toBe(viewport);
  }
  for (const label of ends) {
    expect(app.layout(`role:button[${label}]`)?.clipped).toBe(true);
  }
}
