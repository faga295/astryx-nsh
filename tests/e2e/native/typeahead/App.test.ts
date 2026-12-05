import { expect, open, test } from "nsh/test";
import { openExample } from "../open-example";

test("arrow keys move through suggestions while the input keeps focus", async () => {
  const app = await openExample();
  await app.waitFor("role:combobox[Project]");
  await app.keyboard.press("tab");
  await app.waitFor("role:option[Documentation]");
  await app.keyboard.press("up");
  await app.keyboard.press("return");
  await app.waitFor("role:button[Editor]");
});

test("Typeahead and Tokenizer open named custom dialogs independently from result searches", async () => {
  const app = await open("../../../../../tests/e2e/fixtures/SearchMenu.tsx", {locale: "en"});
  await app.type("role:combobox[Person]", "Lucy");
  await app.keyboard.press("down");
  await app.waitFor("text:Search requests: 0");
  await app.press("role:button[Open person]");
  await app.waitFor("role:dialog[Person actions]");
  await app.waitFor("text:Search text: Lucy");
  await app.press("role:button[Done]");
  await app.waitFor("text:Open events: +-");
  await app.press("role:button[Open team]");
  await app.waitFor("role:dialog[Team actions]");
  await app.keyboard.press("escape");
  await app.waitUntil(() => !app.shows("role:dialog[Team actions]"));
  await app.waitFor("text:Search requests: 0");
});

test("picking an option can switch the open list to a dialog on the same field", async () => {
  const app = await open("../../../../../tests/e2e/fixtures/SearchMenu.tsx", {locale: "en"});
  await app.press("role:button[Switch role]");
  await app.type("role:combobox[Person]", "Ada");
  await app.waitFor("role:option[Ada]");
  await app.waitFor("text:Open events: +");
  await app.keyboard.press("return");
  await app.waitFor("role:dialog[Person actions]");
  await app.waitFor("text:Open events: +");
  await app.press("role:button[Done]");
  await app.waitFor("text:Open events: +-");
});

test("picking a token can switch the open list directly to a dialog", async () => {
  const app = await open("../../../../../tests/e2e/fixtures/SearchMenu.tsx", {locale: "en"});
  await app.press("role:button[Switch team role]");
  await app.type("role:combobox[Team]", "Ada");
  await app.waitFor("role:option[Ada]");
  await app.waitFor("text:Team events: +");
  await app.keyboard.press("return");
  await app.waitFor("role:dialog[Team actions]");
  await app.waitFor("text:Team events: +");
  await app.press("role:button[Done]");
  await app.waitFor("text:Team events: +-");
});

test("custom result layouts retain the native list and its keyboard selection", async () => {
  const app = await open("../../../../../tests/e2e/fixtures/SearchListbox.tsx", {locale: "en"});
  for (const [field, prefix, selected] of [
    ["Fruit", "Single", "Picked See all results"],
    ["Basket", "Multi", "Basket contains See all results"],
  ]) {
    await app.type("role:combobox[" + field + "]", "ap");
    await app.waitFor("text:" + prefix + " results for ap");
    await app.waitFor("text:Arrow keys move");
    await app.waitFor("role:option[See all results]");
    await app.keyboard.press("down");
    await app.keyboard.press("down");
    await app.keyboard.press("return");
    await app.waitFor("text:" + selected);
  }
});

test("a failed search keeps the highlighted option from a partial response", async () => {
  const app = await open("../../../../../tests/e2e/fixtures/SearchListbox.tsx", {locale: "en"});
  for (const [field, prefix, selected] of [
    ["Fruit", "Single", "Picked Apricot"],
    ["Basket", "Multi", "Basket contains Apricot"],
  ]) {
    await app.type("role:combobox[" + field + "]", "stream");
    await app.waitFor("role:option[Apricot]");
    await app.keyboard.press("down");
    await app.hover("text:" + prefix + " results for stream");
    await app.waitFor("role:option[Pear]");
    await app.hover("text:Searching");
    await app.waitFor("text:Arrow keys move");
    await app.keyboard.press("return");
    await app.waitFor("text:" + selected);
  }
});

test("the base input stays editable after a pick and dismisses without clearing typed text", async () => {
  const app = await open("../../../../../tests/e2e/fixtures/BaseTypeahead.tsx", {locale: "en"});
  const field = "role:combobox[Member]";
  await app.waitFor(field);
  await app.keyboard.press("tab");
  await app.waitFor("role:option[Alpha]");
  await app.keyboard.press("end");
  await app.keyboard.press("return");
  await app.waitFor("text:Selection second");
  await app.type(field, "alp");
  await app.waitFor("role:option[Alpha]");
  await app.keyboard.press("escape");
  await app.waitUntil(() => !app.shows("role:listbox"));
  await app.waitFor("text:Query [alp]");
  await app.keyboard.press("down");
  await app.waitFor("role:option[Alpha]");
});

test("result groups share the displayed cursor and local creation stays after the groups", async () => {
  const app = await open("../../../../../tests/e2e/fixtures/SearchGroups.tsx", {locale: "en"});
  const directory = "role:combobox[Directory]";
  await app.type(directory, "stream");
  await app.waitFor("role:group[Members]");
  await app.waitFor("role:group[Actions]");
  await app.keyboard.press("down");
  await app.hover("text:Finish stream");
  await app.waitFor("role:option[Guide]");
  await app.keyboard.press("return");
  await app.waitFor("text:Chosen a");
  const tags = "role:combobox[Tags]";
  await app.type(tags, "new");
  await app.waitFor('role:option[Create "new"]');
  await app.keyboard.press("end");
  await app.keyboard.press("return");
  await app.waitFor("text:Change create new");
  await app.type(tags, "QA");
  await app.waitFor('role:option[Create "QA"]');
  await app.keyboard.press("return");
  await app.waitFor("text:Change create new,QA");
  await app.waitFor("text:QA requests 0");
});

test("an open base menu follows a caller-owned anchor and enforces its minimum width", async () => {
  const app = await open("../../../../../tests/e2e/fixtures/BaseTypeaheadAnchor.tsx", {locale: "en", width: 640, height: 480});
  const field = "role:combobox[Anchored field]";
  for (const [query, width] of [["open", 210], ["wider", 270], ["tiny", 210], ["larger", 320], ["fallback", 120], ["cap", 608]] as const) {
    await app.clear(field);
    await app.type(field, query);
    await app.waitFor("role:option[Alpha]");
    await app.waitFor("text:Popup width " + width);
    if (query === "open") {
      await app.hover("id:external-anchor");
      await app.waitFor("text:Popup width 250");
    }
  }
  await app.keyboard.press("escape");
  await app.waitUntil(() => !app.shows("role:listbox"));
});

test("a base search appends the caller's entries after settled groups and offers short queries locally", async () => {
  const app = await open("../../../../../tests/e2e/fixtures/BaseQueryEntries.tsx", {locale: "en"});
  const field = "role:combobox[Derived]";
  await app.type(field, "QA");
  await app.waitFor("role:option[Use QA]");
  await app.waitFor("text:Requests 0");
  await app.keyboard.press("return");
  await app.waitFor("text:Selected QA");
  await app.type(field, "stream");
  await app.waitFor("role:option[Beta]");
  expect(app.shows("role:option[Use stream]")).toBe(false);
  await app.hover("text:Finish answer");
  await app.waitFor("text:Derived stream from 2");
  await app.waitFor("role:option[Use stream]");
  await app.keyboard.press("end");
  await app.keyboard.press("return");
  await app.waitFor("text:Selected stream");
  const tokens = "role:combobox[Creatable]";
  await app.type(tokens, "failed");
  await app.waitFor("role:option[No results found]");
  expect(app.shows('role:option[Create "failed"]')).toBe(false);
  await app.clear(tokens);
  await app.type(tokens, "partial");
  await app.waitFor("role:option[Beta]");
  await app.hover("text:Reject answer");
  await app.waitFor('role:option[Create "partial"]');
});

test("base input styles update on the field and a read-only field can return to editing", async () => {
  const app = await open("../../../../../tests/e2e/fixtures/BaseInputProps.tsx", {locale: "en"});
  const member = "role:combobox[Member]";
  await app.waitFor(member);
  expect(app.layout(member)?.width).toBe(210);
  await app.hover("text:Remove inline style");
  await app.waitUntil(() => app.layout(member)?.width === 190);
  await app.press("role:button[Focus member]");
  await app.keyboard.press("a");
  expect(app.value(member)).toBe("");

  await app.press("role:button[Toggle read-only]");
  await app.type("label:Before member", "x");
  await app.keyboard.press("tab");
  await app.waitFor("role:option[Ada]");
  await app.keyboard.press("a");
  await app.waitUntil(() => app.value(member) === "a");
  await app.keyboard.press("return");
  await app.waitFor("text:Chosen Ada");
});

test("source cancellation follows short edits, regular searches, dismissal and owner disposal", async () => {
  const app = await open("../../../../../tests/e2e/fixtures/ShortSearchCancellation.tsx", {locale: "en"});
  const field = "role:combobox[Derived]";
  await app.type(field, "Q");
  await app.waitFor("role:option[Local [Q]]");
  await app.waitFor("text:Trace: edit [Q] / cancel / derive [Q]");
  await app.type(field, "A");
  await app.waitFor("text:Trace: edit [Q] / cancel / derive [Q] / edit [QA] / cancel / derive [QA]");
  await app.type(field, "X");
  const searched = "Trace: edit [Q] / cancel / derive [Q] / edit [QA] / cancel / derive [QA] / edit [QAX] / cancel / search QAX / derive [QAX]";
  await app.waitFor("text:" + searched);
  await app.keyboard.press("escape");
  await app.waitFor("text:" + searched + " / cancel");
  await app.press("role:button[Unmount idle field]");
  await app.waitFor("text:" + searched + " / cancel / remove idle / idle cancel");
});

test("reopening a hidden search keeps its rows and pending answer on macOS", async () => {
  const app = await open("../../../../../tests/e2e/fixtures/SearchReopen.tsx", {locale: "en"});
  const field = "role:combobox[Lookup]";
  await app.keyboard.press("tab");
  await app.waitFor("role:option[A focus]");
  await app.keyboard.press("escape");
  await app.waitUntil(() => !app.shows("role:listbox"));
  await app.keyboard.press("down");
  await app.waitFor("role:option[A focus]");
  await app.waitFor("text:Calls A focus");
  await app.type(field, "q");
  await app.waitFor("text:Calls A focus / A q");
  await app.keyboard.press("escape");
  await app.hover("text:Finish request");
  await app.waitFor("text:Calls A focus / A q / finished");
  expect(app.shows("role:listbox")).toBe(false);
  await app.keyboard.press("down");
  await app.waitFor("role:option[A q]");
  await app.waitFor("text:Calls A focus / A q / finished");
});

test("changing only the data source keeps a visible option selectable on macOS", async () => {
  const app = await open("../../../../../tests/e2e/fixtures/SearchSourceSwap.tsx", {locale: "en"});
  await app.type("role:combobox[Lookup]", "");
  await app.waitFor("role:option[A second]");
  await app.keyboard.press("end");
  await app.hover("text:Use B");
  await app.waitFor("text:Provider B");
  await app.waitFor("text:Reads A focus");
  await app.keyboard.press("return");
  await app.waitFor("text:Chosen A second");
  await app.keyboard.press("down");
  await app.waitFor("role:option[B first]");
  await app.waitFor("text:Reads A focus / B focus");
});
