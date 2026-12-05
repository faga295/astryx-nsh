import { expect, open, test } from "nsh/test";
import { addTokenFromLayer } from "./overflow-flow";

test("the TSX tokenizer opens its layer and creates a tag", addTokenFromLayer);

test("the sheet saves once and Escape after undo leaves the committed selection intact", async () => {
  const app = await open("../../../../../tests/e2e/fixtures/TokenizerSheet.tsx", {locale: "en"});
  async function openTeam() {
    await app.press("role:button[Focus team]");
    await app.keyboard.press("space");
    await app.waitFor("role:dialog[Team]");
  }
  await app.press("role:button[Open via handle]");
  await app.waitFor("text:Open events: 0");
  await openTeam();
  await app.press("role:checkbox[Ada]");
  const lin = "role:checkbox[Lin]";
  expect(app.accessibility(lin)?.disabled).toBe(true);
  expect(app.accessibility("role:checkbox[Ada]")?.disabled).toBe(false);
  await app.press("role:checkbox[Ada]");
  expect(app.accessibility(lin)?.disabled).toBe(false);
  await app.press(lin);
  await app.waitFor("label:Added Lin");
  await app.press(lin);
  await app.press("role:checkbox[Ada]");
  await app.press("role:button[Save]");
  await app.waitFor("text:Saved: Sam,Ada");
  await app.waitFor("text:Change: add Ada");
  await openTeam();
  await app.press("role:checkbox[Sam]");
  await app.press("role:checkbox[Sam]");
  await app.keyboard.press("escape");
  await app.waitUntil(() => !app.shows("role:dialog[Team]"));
  await app.waitFor("text:Open events: 0");
  await app.waitFor("text:Saved: Sam,Ada");
  await app.waitFor("text:Commits: 1");
  await app.press("role:button[Use adaptive]");
  await app.waitFor("role:combobox[Team]");
});

test("an over-limit sheet explains why Save is disabled and permits a repaired draft", async () => {
  const app = await open("../../../../../tests/e2e/fixtures/TokenizerSheet.tsx", {locale: "en"});
  async function openTeam() {
    await app.press("role:button[Focus team]");
    await app.keyboard.press("space");
    await app.waitFor("role:dialog[Team]");
  }
  const save = "role:button[Save]";
  const clear = "role:button[Clear all]";
  await openTeam();
  await app.press("role:checkbox[Ada]");
  await app.press(save);
  await app.waitFor("text:Commits: 1");
  await app.press("role:button[Limit to one]");
  await openTeam();
  expect(app.accessibility(save)?.disabled).toBe(true);
  expect(app.accessibility(save)?.description).toBe("Select up to 1 item");
  let confirmations = 0;
  app.onDialog(() => {
    confirmations++;
    return "Cancel";
  });
  await app.press(clear);
  await app.waitUntil(() => confirmations === 1);
  await app.keyboard.press("tab");
  await app.keyboard.press("space");
  expect(app.value("label:Search Team")).toBe("");
  expect(app.shows("role:dialog[Team]")).toBe(true);
  await app.keyboard.press("shift+tab");
  await app.keyboard.press("space");
  await app.waitUntil(() => confirmations === 2);
  await app.press("role:checkbox[Sam]");
  expect(app.accessibility(save)?.disabled).toBe(false);
  await app.press(save);
  await app.waitFor("text:Saved: Ada");
  await app.waitFor("text:Change: remove Sam");
  await openTeam();
  app.onDialog(() => "Clear selection");
  await app.press(clear);
  await app.waitUntil(() => app.accessibility(clear)?.disabled === true);
  expect(app.accessibility(clear)?.description).toBe("Nothing selected");
  await app.waitFor("label:All items removed");
  await app.keyboard.press("space");
  expect(app.shows("role:dialog[Team]")).toBe(true);
  await app.keyboard.press("tab");
  await app.keyboard.press("space");
  await app.waitFor("text:Commits: 3");
});

test("sheet result counts include hidden matches and announce draft edits within the dialog", async () => {
  const app = await open("../../../../../tests/e2e/fixtures/TokenizerSheetSearch.tsx", {locale: "en"});
  await app.keyboard.press("tab");
  await app.keyboard.press("space");
  await app.waitFor("role:dialog[People]");
  await app.type("label:Search People", "te");
  await app.waitFor("label:3 results");
  await app.press("role:checkbox[Terry]");
  await app.waitFor("label:Added Terry");
  await app.press("role:checkbox[Tessa]");
  await app.waitFor("label:Removed Tessa");
});

test("Tab visits both unavailable choices before the footer and can return to the selected row", async () => {
  const app = await open("../../../../../tests/e2e/fixtures/TokenizerSheet.tsx", {locale: "en"});
  await app.press("role:button[Limit to one]");
  await app.press("role:button[Focus team]");
  await app.keyboard.press("space");
  await app.waitFor("role:checkbox[Lin]");
  await app.keyboard.press("tab");
  await app.keyboard.press("space");
  await app.waitFor("label:Removed Sam");
  await app.keyboard.press("space");
  await app.waitFor("label:Added Sam");
  expect(app.accessibility("role:checkbox[Lin]")?.disabled).toBe(true);
  await app.keyboard.press("tab"); // Lin, unavailable
  await app.keyboard.press("space");
  await app.keyboard.press("tab"); // Ada, unavailable
  await app.keyboard.press("space");
  expect(app.accessibility("role:checkbox[Lin]")?.disabled).toBe(true);
  expect(app.accessibility("role:checkbox[Ada]")?.disabled).toBe(true);
  await app.keyboard.press("shift+tab");
  await app.keyboard.press("shift+tab");
  await app.keyboard.press("space");
  await app.waitFor("label:Removed Sam");
  await app.keyboard.press("tab");
  await app.keyboard.press("space");
  await app.waitFor("label:Added Lin");
  await app.press("role:button[Save]");
  await app.waitFor("text:Saved: Lin");
});

test("discard and save return to the Tokenizer inside its host sheet", async () => {
  const app = await open("../../../../../tests/e2e/fixtures/TokenizerHostedSheet.tsx", {locale: "en"});
  await app.press("role:button[Open step]");
  await app.waitFor("role:dialog[Value]");
  await app.press("text:Design");
  await app.waitFor("role:dialog[Tags]");
  await app.press("role:checkbox[Engineering]");
  app.onDialog(() => "Discard changes");
  await app.keyboard.press("escape");
  await app.waitUntil(() => !app.shows("role:dialog[Tags]"));
  await app.waitFor("text:Saved tags: Design");
  await app.keyboard.press("space");
  await app.waitFor("role:dialog[Tags]");
  app.onDialog(() => "Clear selection");
  await app.press("role:button[Clear all]");
  await app.waitFor("label:All items removed");
  await app.keyboard.press("tab");
  await app.keyboard.press("space");
  await app.waitUntil(() => !app.shows("role:dialog[Tags]"));
  await app.waitFor("role:dialog[Value]");
  expect(app.shows("text:Saved tags: Design")).toBe(false);
  await app.keyboard.press("escape");
  await app.waitUntil(() => !app.shows("role:dialog[Value]"));
});

test("a static source returns the original member selected by keyword", async () => {
  const app = await open("../../../../../tests/e2e/fixtures/StaticSearchSource.tsx", {locale: "en"});
  await app.waitFor("text:Static source ready");
  await app.type("role:combobox[Member]", "engi");
  await app.press("role:option[Sam]");
  await app.waitFor("text:add Engineer");
  await app.waitFor("text:Selected Engineer");
  await app.keyboard.press("backspace");
  await app.waitFor("text:remove Engineer");
  await app.type("role:combobox[Owner]", "analyst");
  await app.press("role:option[Ada]");
  await app.waitFor("text:Owner alias: Analyst");
});

test("a focus-list pick keeps the next loaded token available", async () => {
  const app = await open("../../../../../tests/e2e/fixtures/SearchSelection.tsx", {locale: "en"});
  await app.type("role:combobox[Trees]", "");
  await app.waitFor("role:option[Oak]");
  await app.press("role:option[Oak]");
  await app.waitUntil(() => !app.shows("role:option[Oak]"));
  await app.waitFor("role:option[Pine]");
  await app.keyboard.press("return");
  await app.waitUntil(() => !app.shows("role:option[Pine]"));
  await app.waitFor("role:option[Maple]");
  await app.keyboard.press("return");
  await app.waitUntil(() => !app.shows("role:listbox"));
  await app.waitFor("text:Trace: load choices / choose Oak / cancel choices / choose Pine / cancel choices / cancel choices / choose Maple / cancel choices / cancel choices");
});

test("external commits reload the focus list and replace a pending typed debounce", async () => {
  const app = await open("../../../../../tests/e2e/fixtures/TokenizerCommits.tsx", {locale: "en"});
  const field = "role:combobox[Members]";
  await app.type(field, "");
  await app.waitFor("role:option[Snapshot 1]");
  await app.hover("text:Hold replies");
  await app.hover("text:Select Bob");
  await app.waitFor("text:Reads 2 focus/focus");
  await app.waitFor("role:option[Charlie]");
  expect(app.shows("role:option[Bob]")).toBe(false);
  await app.hover("text:Finish latest");
  await app.waitFor("role:option[Snapshot 2]");
  await app.waitFor("role:option[Alice]");
  await app.keyboard.press("escape");
  await app.hover("text:Select Alice");
  expect(app.shows("role:listbox")).toBe(false);
  await app.hover("text:Delay searches");
  await app.type(field, "q");
  await app.hover("text:Select Charlie");
  await app.waitFor("text:Reads 3 focus/focus/q");
  await app.hover("text:Publish latest");
  await app.waitFor("role:option[Snapshot 3]");
  expect(app.shows("role:option[Charlie]")).toBe(false);
});

test("removing a token button returns to the field and reloads its focus choices", async () => {
  const app = await open("../../../../../tests/e2e/fixtures/TokenizerCommits.tsx", {locale: "en"});
  await app.type("role:combobox[Members]", "");
  await app.waitFor("role:option[Snapshot 1]");
  await app.keyboard.press("escape");
  await app.waitUntil(() => !app.shows("role:listbox"));
  await app.press("role:button[Remove Alice]");
  await app.waitFor("role:option[Alice]");
  await app.waitFor("text:Reads 2 focus/focus");
});

test("dialog and drawer token edits update their polite status", async () => {
  const app = await open("../../../../../tests/e2e/fixtures/TokenAnnouncements.tsx", {locale: "en"});
  for (const kind of ["dialog", "drawer"]) {
    await app.press("role:button[Open " + kind + "]");
    const label = kind === "dialog" ? "Dialog people" : "Drawer people";
    await app.type("label:" + label, "Bob");
    await app.waitFor("role:option[Bob]");
    await app.press("role:option[Bob]");
    await app.waitFor("role:summary[Added Bob]");
    await app.press("role:button[Remove Bob]");
    await app.waitFor("role:summary[Removed Bob]");
    await app.press("role:button[Done]");
  }
});
