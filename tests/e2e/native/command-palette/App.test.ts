import { expect, open, test } from "nsh/test";
import { runSecondCommand } from "./palette-flow";

test("the TSX command palette runs the keyboard selection", runSecondCommand);

test("groups own the options they name in built-in and caller-supplied content", async () => {
  const app = await open("../../../../../tests/e2e/fixtures/SearchGroups.tsx", {locale: "en"});
  await app.press("role:button[Show commands]");
  await app.waitFor("role:group[Members]");
  await app.waitFor("role:group[Recent]");
  await app.press("role:button[Rename group]");
  await app.waitFor("role:group[Pinned]");
  await app.waitFor("text:Shared command group");
  await app.press("role:option[Beta]");
  await app.waitFor("text:Change command b");
});

test("standalone and embedded palette parts select from their own lists", async () => {
  const app = await open("../../../../../tests/e2e/fixtures/PaletteParts.tsx", {locale: "en"});
  await app.waitFor("text:Shared exports");
  await app.waitFor("role:listbox[Pinned commands]");
  await app.waitFor("text:Navigate");
  await app.press("text:Edit");
  await app.waitFor("text:Chosen edit");
  await app.press("role:button[Show palette]");
  await app.waitFor("text:Type to search");
  await app.waitFor("text:Custom footer");
  await app.type("role:combobox[Search commands]", "all");
  await app.waitFor("role:option[Last command]");
  await app.keyboard.press("pagedown");
  await app.keyboard.press("return");
  await app.waitFor("text:Chosen last");
  await app.press("role:button[Open modal palette]");
  await app.waitFor("role:dialog[Command palette]");
  await app.type("role:combobox[Search commands]", "");
  await app.keyboard.press("escape");
  await app.waitUntil(() => !app.shows("role:dialog[Command palette]"));
});

test("pending searches filter the last answer and ignore a replaced source", async () => {
  const app = await open("../../../../../tests/e2e/fixtures/PaletteSearch.tsx", {locale: "en"});
  const field = "role:combobox[Search commands]";
  await app.waitFor("role:option[Apple]");
  await app.type(field, "plu");
  await app.waitFor("role:button[Finish [plu]]");
  await app.waitFor("role:option[Plum]");
  await app.waitUntil(() => !app.shows("role:option[Apple]"));
  await app.waitFor("role:summary[Loading]");
  await app.press("role:button[Switch source]");
  await app.waitFor("role:option[New plu]");
  await app.press("role:button[Finish [plu]]");
  await app.waitFor("text:Finished [plu]");
  await app.waitFor("role:option[New plu]");
  await app.waitFor("role:summary[1 result]");
});

test("a custom palette context only controls its owning panel", async () => {
  const app = await open("../../../../../tests/e2e/fixtures/PaletteContext.tsx", {locale: "en", width: 650, height: 700});
  await app.waitFor("text:Outside palette");
  await app.waitFor("text:A S");
  await app.waitFor("text:B S");
  await app.press("role:button[A highlight]");
  await app.press("role:button[A keys]");
  await app.press("role:button[A select]");
  await app.waitFor("text:A chosen save");
  await app.waitFor("text:B chosen none");
  await app.press("role:button[A close]");
  await app.waitUntil(() => !app.shows("role:combobox[A query]"));
  await app.press("role:button[Use old context]");
  await app.waitFor("text:A chosen save");
  await app.press("role:button[B select]");
  await app.waitFor("text:B chosen save");
  await app.type("role:textbox[Custom B query]", "over");
  await app.waitUntil(() => !app.shows("text:B S"));
  await app.keyboard.press("down");
  await app.keyboard.press("return");
  await app.waitFor("text:B chosen overview");
});

test("the input callback can veto palette keys before the selection changes", async () => {
  const app = await open("../../../../../tests/e2e/fixtures/PaletteInputEvents.tsx", {locale: "en"});
  const field = "role:combobox[Filter files]";
  await app.type(field, "");
  await app.waitFor("text:Focused []");
  await app.keyboard.press("up");
  await app.waitFor("text:Keys [ArrowUp]");
  await app.keyboard.press("escape");
  await app.waitFor("text:Keys [ArrowUp,Escape]");
  await app.keyboard.press("return");
  await app.waitFor("text:Keys [ArrowUp,Escape,Enter]");
  await app.waitFor(field);
  await app.press("role:button[Allow keys]");
  await app.type(field, "file");
  await app.keyboard.press("down");
  await app.keyboard.press("return");
  await app.waitFor("text:Chosen open");
  await app.waitUntil(() => !app.shows(field));
  await app.press("role:button[Open modal]");
  const dialog = "role:dialog[Command palette]";
  await app.waitFor(dialog);
  await app.type(field, "");
  await app.keyboard.press("escape");
  await app.waitFor("role:button[Allow dismissal]");
  await app.press("role:button[Allow dismissal]");
  await app.type(field, "");
  await app.keyboard.press("escape");
  await app.waitUntil(() => !app.shows(dialog));
});

test("standalone popup fields retain their role and use their caller's expansion state", async () => {
  const app = await open("../../../../../tests/e2e/fixtures/PalettePopup.tsx", {locale: "en", width: 650, height: 700});
  const finder = "role:combobox[File finder]";
  await app.waitFor(finder);
  expect(app.accessibility(finder)?.expanded == null).toBe(true);
  await app.press("role:button[Toggle caller popup]");
  await app.waitUntil(() => app.accessibility(finder)?.expanded === true);
  await app.press("role:button[Toggle caller popup]");
  await app.waitUntil(() => app.shows(finder) && app.accessibility(finder)?.expanded == null);
  expect(app.accessibility("role:combobox[Explicit closed]")?.expanded).toBe(false);
  expect(app.accessibility("role:combobox[Controls only]")?.expanded).toBe(true);
  await app.waitFor("role:search[Plain field]");
  await app.waitFor("role:textbox[Explicit text]");
  await app.waitFor("role:option[Read file]");
  expect(app.accessibility("role:combobox[Palette field]")?.expanded).toBe(true);
});

test("a picker keeps its selection while the user navigates to another command", async () => {
  const app = await open("../../../../../tests/e2e/fixtures/PalettePicker.tsx", {locale: "en", width: 600, height: 480});
  await app.press("role:button[Open modal picker]");
  const field = "role:combobox[Search commands]";
  await app.waitFor(field);
  await app.waitFor("text:Current 30");
  await app.waitUntil(() => app.layout("text:Current 30")?.clipped === false);
  await app.keyboard.press("return");
  await app.waitFor("text:Chosen [30]");
  await app.press("role:button[Open modal picker]");
  await app.waitFor("text:Current 30");
  await app.keyboard.press("pageup");
  await app.keyboard.press("return");
  await app.waitFor("text:Chosen [0]");
  await app.waitUntil(() => !app.shows(field));

  await app.press("role:button[Open inline picker]");
  await app.waitFor("text:Run 1");
  expect(app.layout("text:Current 30")?.clipped).toBe(true);
  await app.type(field, "");
  await app.hover("text:Run 1");
  await app.keyboard.press("return");
  await app.waitFor("text:Chosen [1]");

  await app.press("role:button[Open inline dialog]");
  const toggle = "role:button[Toggle highlight]";
  await app.waitFor(toggle);
  expect(app.layout("text:Standalone end")?.clipped).toBe(true);
  await app.press(toggle);
  await app.press(toggle);
  await app.waitUntil(() => app.layout("text:Standalone end")?.clipped === false);
});

test("a named standalone option exposes its host ref and pointer events", async () => {
  const app = await open("../../../../../tests/e2e/fixtures/PaletteItemHost.tsx", {locale: "en"});
  await app.waitFor("role:option[Open settings]");
  await app.waitFor("role:option[Via ARIA]");
  await app.hover("text:Settings icon");
  await app.waitFor("text:Pointer mouse mouseenter true true true false");
  await app.press("role:button[Measure option]");
  await app.waitFor("text:Measured 190x42");
  await app.press("role:button[Rename option]");
  await app.waitFor("role:option[Preferences]");
  await app.press("role:option[Preferences]");
  await app.waitFor("text:Chosen settings");
  await app.press("role:option[Back to files]");
  await app.waitFor("text:Chosen back");
  await app.press("role:button[Toggle option]");
  await app.press("role:button[Measure option]");
  await app.waitFor("text:Measured unmounted");
  await app.press("role:button[Toggle option]");
  await app.waitFor("role:option[Preferences]");
  await app.press("role:button[Measure option]");
  await app.waitFor("text:Measured 190x42");
});
