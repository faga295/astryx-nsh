import { openExample } from "../open-example";

export async function addTokenFromLayer() {
  const app = await openExample({ locale: "en-US", localeSettings: { languages: ["en-US"] } });
  const placeholder = "role:group[Tags]";
  const input = "role:combobox[Tags]";
  await app.waitFor(placeholder);
  await app.press(placeholder);
  await app.waitFor(input);
  await app.type(input, "Research");
  await app.waitFor('role:option[Create "Research"]');
  await app.keyboard.press("return");
  await app.waitFor("role:button[Remove Research]");
}
