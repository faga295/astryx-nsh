import { openExample } from "../open-example";

export async function editFilter() {
  const app = await openExample({
    locale: "en-US",
    localeSettings: { languages: ["en-US"] },
  });
  const search = "role:combobox[Search projects]";
  await app.waitFor(search);
  await app.type(search, "Name");
  await app.waitFor("role:option[Name]");
  await app.keyboard.press("return");
  const value = "role:textbox[Value]";
  await app.waitFor(value);
  await app.type(value, "alpha");
  await app.press("role:button[Apply]");
  await app.waitFor("role:button[Name: contains alpha]");
  await app.press("role:button[Clear all]");
  await app.waitUntil(() => !app.shows("role:button[Name: contains alpha]"));
}
