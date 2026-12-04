import { expect } from "nsh/test";
import { openExample } from "../open-example";

export async function followSection() {
  const app = await openExample();
  await app.waitFor("role:link[Keyboard shortcuts]");
  await app.press("role:link[Keyboard shortcuts]");
  await app.waitFor("Reading shortcuts");
  expect(app.accessibility("role:header[Keyboard shortcuts]")?.level).toBe(2);
  await app.press("role:link[Installation]");
  await app.waitFor("Reading installation");
  expect(app.accessibility("role:group[Installation]")?.label).toBe("Installation");
  await app.keyboard.press("tab");
  await app.keyboard.press("return");
  await app.waitFor("Installation checked");
}
