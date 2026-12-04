import { openExample } from "../open-example";

export async function runSecondCommand() {
  const app = await openExample({locale: "en"});
  await app.waitFor("role:option[Open]");
  await app.type("role:combobox[Search commands]", "");
  await app.keyboard.press("down");
  await app.keyboard.press("down");
  await app.keyboard.press("return");
  await app.waitFor("Ran Save");
}
