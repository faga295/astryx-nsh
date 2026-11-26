import { expect, open, test } from "nsh/test";

const summary =
  "The agent reviewed the workspace, updated three files, and ran the checks. 它已完成检查。";

test("Text preserves the full accessible content and leaves keyboard focus to controls", async () => {
  const app = await open("./Text.tsx");
  const text = "id:summary";
  const clampedHeight = app.layout(text)?.height ?? 0;
  expect(clampedHeight).toBeGreaterThan(0);
  expect(app.accessibility(text)?.name).toBe(summary);

  await app.keyboard.press("tab");
  await app.keyboard.press("return");
  await app.waitFor("Show fewer lines");
  expect(app.layout(text)?.height ?? 0).toBeGreaterThan(clampedHeight);
  expect(app.texts()).toContain(summary);

  await app.keyboard.press("return");
  await app.waitFor("Show all lines");
  expect(app.layout(text)?.height).toBe(clampedHeight);
});

test("Text applies semantic typography and reacts to theme and weight changes", async () => {
  const app = await open("./Text.tsx");
  expect(app.spanStyle("text:Workspace activity").fontSize).toBe(29);
  expect(app.spanStyle("text:Session summary").fontSize).toBe(12);
  await app.setColorScheme("light");
  expect(app.spanStyle("text:Session summary").color).toBe("#474747ff");
  await app.setColorScheme("dark");
  expect(app.spanStyle("text:Session summary").color).toBe("#9e9e9eff");
  expect(app.spanStyle("text:12 / 24").fontFamily).toBe("monospace");
  expect(app.spanStyle("text:12 / 24").fontWeight).toBe(400);
  await app.press("Toggle bold total");
  expect(app.spanStyle("text:12 / 24").fontWeight).toBe(700);
});
