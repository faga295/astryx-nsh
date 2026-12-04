import { open, test } from "nsh/test";
import { editFilter } from "./filter-flow";

test("the TSX search adds and clears an editable filter", editFilter);

test("content search caps typed matches and Return selects the visible suggestion", async () => {
  const app = await open(
    "../../../../../tests/e2e/fixtures/PowerSearchSheet.tsx",
    { locale: "en" },
  );
  await app.press("role:button[Enable content search]");
  await app.press("role:button[Projects Filter projects]");
  await app.waitFor("role:button[Size]");
  await app.type("role:search[Search]", "siz");
  await app.waitFor('role:button["siz"]');
  await app.waitUntil(() => !app.shows("role:button[Size]"));
  await app.keyboard.press("return");
  await app.waitFor("role:dialog[Filters]");
  await app.press("role:button[Done]");
  await app.waitFor("text:Committed [siz]");
});

test("content search moves focus through suggestions and announces a dead end in its sheet", async () => {
  const app = await open(
    "../../../../../tests/e2e/fixtures/PowerSearchSheet.tsx",
    { locale: "en" },
  );
  await app.press("role:button[Enable content search]");
  await app.press("role:button[Projects Filter projects]");
  await app.type("role:search[Search]", "");
  await app.keyboard.press("down");
  await app.keyboard.press("down");
  await app.keyboard.press("return");
  await app.waitFor("role:dialog[Name contains]");
  await app.press("role:button[Cancel]");
  await app.type("role:search[Search]", "Due");
  await app.waitFor("role:header[No results found]");
  await app.waitFor("text:Try a different search.");
  await app.waitFor("role:summary[No results found Try a different search.]");
});

test("the filter sheet holds a new filter until Done and restores the field", async () => {
  const app = await open(
    "../../../../../tests/e2e/fixtures/PowerSearchSheet.tsx",
    { locale: "en" },
  );
  await app.press("role:button[Projects Filter projects]");
  await app.waitFor("role:dialog[Add filter]");
  await app.press("role:button[Starred]");
  await app.waitFor("role:dialog[Filters]");
  await app.waitFor("text:Callbacks []");
  await app.press("role:button[Done]");
  await app.waitFor("text:Callbacks [add 0 star]");
  await app.waitFor("text:Committed [star]");
  await app.press("role:button[Use popover]");
  await app.waitFor("role:combobox[Projects]");
});

test("a stale filter stays removable and list choices are staged in the sheet", async () => {
  const app = await open(
    "../../../../../tests/e2e/fixtures/PowerSearchSheet.tsx",
    { locale: "en" },
  );
  await app.press("role:button[Load unknown]");
  await app.press("role:button[Projects unknown]");
  await app.press("role:button[unknown op]");
  await app.waitFor("text:This filter is no longer available");
  await app.press("role:button[Cancel]");
  await app.press("role:button[Remove unknown filter]");
  await app.press("role:button[Done]");
  await app.waitFor("text:Callbacks [remove 0 ]");
  await app.press("role:button[Projects Filter projects]");
  await app.press("role:button[Labels]");
  await app.press("role:checkbox[Y]");
  await app.press("role:button[Add filter]");
  await app.waitFor("role:button[Labels includes Y]");
  await app.press("role:button[Done]");
  await app.waitFor("text:Committed [labels]");
});

test("two calendar picks stage a range before the owner receives it", async () => {
  const app = await open(
    "../../../../../tests/e2e/fixtures/PowerSearchSheet.tsx",
    { locale: "en" },
  );
  await app.press("role:button[Projects Filter projects]");
  await app.press("role:button[Window]");
  await app.waitFor("role:dialog[Window between]");
  const now = new Date();
  const month = String(now.getMonth() + 1).padStart(2, "0");
  for (const day of ["11", "18"]) {
    await app.press(
      "role:button[" + now.getFullYear() + "-" + month + "-" + day + "]",
    );
  }
  await app.press("role:button[Add filter]");
  await app.waitFor("role:button[Window between date range]");
  await app.waitFor("text:Callbacks []");
  await app.press("role:button[Done]");
  await app.waitFor("text:Callbacks [add 0 window]");
});

test("Return activates the field or filter row restored after a sheet closes", async () => {
  const app = await open(
    "../../../../../tests/e2e/fixtures/PowerSearchSheet.tsx",
    { locale: "en" },
  );
  const value = "role:dialog[Name contains]";
  await app.press("role:button[Projects Filter projects]");
  await app.press("role:button[Name]");
  await app.waitFor(value);
  await app.press("role:button[Cancel]");
  await app.waitUntil(() => !app.shows(value));
  await app.keyboard.press("return");
  await app.waitFor(value);
  await app.type("role:textbox[Value]", "focus");
  await app.press("role:button[Add filter]");
  await app.waitFor("role:button[Name contains focus]");
  await app.press("role:button[Name contains focus]");
  await app.press("role:button[Cancel]");
  await app.waitUntil(() => !app.shows(value));
  await app.keyboard.press("return");
  await app.waitFor(value);
  await app.press("role:button[Cancel]");
  await app.press("role:button[Done]");
  await app.waitFor("text:Committed [focus]");
  await app.keyboard.press("return");
  await app.waitFor("role:dialog[Filters]");
  await app.press("role:button[Add filter]");
  await app.type("role:textbox[Search filters]", "size");
  await app.keyboard.press("escape");
  await app.waitUntil(() => !app.shows("role:dialog[Add filter]"));
  await app.keyboard.press("return");
  await app.waitFor("role:dialog[Add filter]");
});

test("locking an open picker keeps its fields discoverable and discards any uncommitted change on Done", async () => {
  const app = await open(
    "../../../../../tests/e2e/fixtures/PowerSearchSheet.tsx",
    { locale: "en" },
  );
  await app.press("role:button[Projects Filter projects]");
  await app.waitFor("role:dialog[Add filter]");
  const name = "role:button[Name]";
  await app.press(name);
  await app.press("role:button[Cancel]");
  await app.waitUntil(() => !app.shows("role:dialog[Name contains]"));
  await app.keyboard.press("ctrl+alt+l");
  await app.waitFor("text:Owner locked");
  await app.waitUntil(() => app.accessibility(name)?.disabled === true);
  await app.keyboard.press("return");
  await app.waitFor("role:dialog[Add filter]");
  await app.waitFor("text:Callbacks []");
  await app.keyboard.press("ctrl+alt+l");
  await app.waitUntil(() => app.accessibility(name)?.disabled === false);
  await app.keyboard.press("return");
  await app.waitFor("role:dialog[Name contains]");
  await app.press("role:button[Cancel]");
  await app.press("role:button[Project owner]");
  await app.waitFor("text:Custom editor editable");
  await app.keyboard.press("ctrl+alt+l");
  await app.waitFor("text:Custom editor locked");
  await app.press("role:button[Set owner]");
  await app.waitFor("text:Custom owner empty");
  await app.keyboard.press("ctrl+alt+l");
  await app.waitFor("text:Custom editor editable");
  await app.press("role:button[Set owner]");
  await app.waitFor("text:Custom owner Ada");
  await app.press("role:button[Cancel]");
  await app.press("role:button[Starred]");
  await app.waitFor("role:button[Starred is set]");
  await app.keyboard.press("ctrl+alt+l");
  await app.waitFor("text:Owner locked");
  await app.press("role:button[Done]");
  await app.waitUntil(() => !app.shows("role:dialog[Filters]"));
  await app.waitFor("text:Committed []");
  await app.waitFor("text:Callbacks []");
});

test("custom tokens name the sheet trigger and the trailing action survives presentation changes", async () => {
  const app = await open(
    "../../../../../tests/e2e/fixtures/PowerSearchTokens.tsx",
    { locale: "en" },
  );
  const trigger = "role:button[Projects Scope Display one Display two Display three]";
  const action = "role:button[Save view]";
  await app.waitFor(trigger);
  await app.press(action);
  await app.waitFor("text:1 result");
  await app.waitUntil(() => !app.shows("role:dialog[Filters]"));
  await app.press(trigger);
  await app.waitFor("role:dialog[Filters]");
  await app.press("role:button[Done]");
  await app.press("role:button[Switch presentation]");
  await app.waitFor("role:combobox[Projects]");
  await app.waitFor("text:Editable two");
  await app.press(action);
  await app.waitFor("text:2 results");
  await app.press("role:button[Switch presentation]");
  await app.waitFor(trigger);
  await app.waitFor("role:button[Check filters]");
  await app.press("role:button[Change field action]");
  await app.waitUntil(() => !app.shows(action));
  await app.press("role:button[Save a copy]");
  await app.waitFor("text:12 results");
});

test("the active filter sheet and its enclosing dialog receive result-count changes", async () => {
  const app = await open(
    "../../../../../tests/e2e/fixtures/PowerSearchCount.tsx",
    { locale: "en" },
  );
  await app.press("role:button[Open settings]");
  await app.waitFor("role:dialog[Settings]");
  await app.keyboard.press("ctrl+alt+r");
  await app.waitFor("role:summary[1 result]");
  await app.press("role:button[Hosted projects Name: contains Ada]");
  await app.waitFor("role:dialog[Filters]");
  await app.keyboard.press("ctrl+alt+r");
  await app.keyboard.press("ctrl+alt+r");
  await app.waitFor("role:summary[3 results]");
  await app.press("role:button[Remove Name filter]");
  await app.press("role:button[Done]");
  await app.waitUntil(() => !app.shows("role:dialog[Filters]"));
  await app.waitFor("role:summary[240 results]");
});

test("public configuration commits the first matching enum key and filters its data", async () => {
  const app = await open("../../../../../tests/e2e/fixtures/PowerSearchSuggestions.tsx", { locale: "en" });
  await app.waitFor("text:Matches First,Second");
  await app.press("role:button[Projects Filter projects]");
  await app.type("role:search[Search]", "Color r");
  await app.press("role:button[Color is Red]");
  await app.press("role:button[Done]");
  await app.waitFor("text:Matches First");
  await app.waitFor('text:Saved [["color","is","r1"]]');
});
