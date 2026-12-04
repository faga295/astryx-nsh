import { openExample } from "../open-example";

export async function chooseLastAction() {
  const app = await openExample();
  await app.waitFor("role:button[File actions]");
  await app.keyboard.press("tab");
  await app.keyboard.press("up");
  await app.waitFor("role:menuitem[Duplicate]");
  await app.keyboard.press("return");
  await app.waitFor("Duplicate");
  await app.keyboard.press("down");
  await app.waitFor("role:menuitem[Rename]");
  await app.keyboard.press("escape");
}
