import type { openExample } from "../open-example";

export async function exercise(app: Awaited<ReturnType<typeof openExample>>) {
  await app.press("role:button[Team]");
  await app.waitFor("Engineering");
  await app.type("role:combobox[Search options]", "we");
  await app.keyboard.press("down");
  await app.keyboard.press("return");
  await app.waitFor("Selected: web");
  await app.press("role:button[Clear Team]");
  await app.waitFor("Selected: none");
}
