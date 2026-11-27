import { expect, type App } from "nsh/test";

const summary =
  "The agent reviewed the workspace, updated three files, and ran the checks. 它已完成检查。";

export async function verifyClamping(app: App) {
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
}

export async function verifyTypography(app: App) {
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
}

export async function verifyComposition(app: App) {
  expect(app.layout("id:inline")?.width ?? 0).toBeLessThan(240);
  expect(app.layout("id:block")?.width).toBe(240);
  expect(app.texts()).toContain("Nested emphasis");
  expect(app.spanStyle("id:rich-emphasis").fontWeight).toBe(700);
  expect(app.layout("id:capsize")?.height ?? 0).toBeGreaterThan(
    app.layout("id:two-lines")?.height ?? 0,
  );
}
