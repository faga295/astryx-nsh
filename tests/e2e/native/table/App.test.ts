import { expect, open, test, type AccessibilityNode } from "nsh/test";
import { openExample } from "../open-example";
import { scrollToLastWeek } from "./columns-flow";

test("the TSX table scrolls to the last week and back", scrollToLastWeek);

test("a sortable project header cycles through both directions and restores the input order", async () => {
  const app = await openExample({ locale: "zh-CN", localeSettings: { languages: ["zh-CN"] } });
  const project = "role:button[Project]";
  await app.waitFor(project);
  async function expectSort(description: string, first: "Design" | "Support") {
    await app.waitUntil(() => {
      const top = app.layout("text:" + first);
      const second = app.layout(first === "Design" ? "text:Docs" : "text:Research");
      return !!top && !!second &&
        (app.accessibility(project)?.description ?? "") === description &&
        top.y < second.y;
    });
  }
  await app.press(project);
  await expectSort("升序", "Design");
  await app.press(project);
  await expectSort("降序", "Support");
  await app.press(project);
  await expectSort("", "Design");
});

test("the second page follows the current sort and keeps its table header", async () => {
  const app = await openExample({ locale: "en", localeSettings: { languages: ["en"] } });
  const nav = "role:navigation[Table pagination]";
  await app.waitFor(nav);
  await app.press(nav + " >> role:button[Go to next page]");
  await app.waitFor("text:Research");
  expect(app.shows("text:Design")).toBe(false);
  await app.press("role:button[Project]");
  await app.waitFor("text:Research");
  await app.press("role:button[Project]");
  await app.waitFor("text:Design");
  await app.press(nav + " >> role:button[Go to previous page]");
  await app.waitFor("text:Support");
});

test("bulk selection preserves off-page and disabled rows until the toolbar clears them", async () => {
  const app = await open("../../selection", { locale: "en", localeSettings: { languages: ["en"] } });
  await app.waitFor("text:2 selected");
  await app.waitFor("role:checkbox[Select archived]");
  expect(app.accessibility("role:checkbox[Select archived]")?.disabled).toBe(true);
  expect(app.shows("role:checkbox[Select private]")).toBe(false);
  await app.press("role:checkbox[Select design]");
  await app.waitFor("text:Some visible projects selected");
  await app.waitUntil(() => app.accessibility("role:checkbox[Select all rows]")?.checked === "mixed");
  await app.waitUntil(() => app.accessibility("role:row >> nth=1")?.selected === true);
  await app.press("role:checkbox[Select all rows]");
  await app.waitFor("text:Selected keys: archived, design, docs, other-page");
  await app.waitFor("text:4 selected");
  await app.press("role:button[Toggle empty filter]");
  await app.waitFor("text:No visible projects selected");
  await app.press("role:checkbox[Select all rows]");
  await app.waitFor("text:4 selected");
  await app.press("role:button[Toggle empty filter]");
  await app.press("role:checkbox[Select all rows]");
  await app.waitFor("text:Selected keys: archived, other-page");
  await app.press("role:button[Change page]");
  await app.waitFor("role:checkbox[Select other-page]");
  await app.waitFor("text:All visible projects selected");
  await app.press("role:button[Unselect All]");
  await app.waitUntil(() => !app.shows("role:toolbar[Bulk actions]"));
});

test("column settings reorder data columns and preserve the selection column", async () => {
  const app = await open("../../selection", { locale: "en", localeSettings: { languages: ["en"] } });
  await app.waitFor("role:checkbox[Select design]");
  expect(app.shows("text:Enabled")).toBe(false);
  await app.press("role:button[Show Enabled first]");
  await app.waitUntil(() => {
    const enabled = app.layout("text:Enabled");
    const project = app.layout("text:Project");
    return !!enabled && !!project && enabled.x < project.x;
  });
  await app.waitFor("role:checkbox[Select design]");
  await app.press("role:button[Reset columns]");
  await app.waitUntil(() => !app.shows("text:Enabled"));
  await app.waitFor("text:Project");
});

test("tree state flattens expanded branches and preserves child expansion when a parent closes", async () => {
  const app = await open("../../tree-state", { locale: "en" });
  await app.waitFor("text:Some folders expanded");
  await app.waitFor("role:columnheader[Row status]");
  await app.waitFor("role:image[Draft]");
  await app.waitFor("role:image[Ready]");
  await app.press("role:button[Toggle review]");
  await app.waitFor("role:image[In review]");
  await app.waitFor("text:Design");
  expect(app.shows("text:API")).toBe(false);
  await app.press("role:button[Expand Docs]");
  await app.waitFor("text:API");
  await app.waitFor("text:All folders expanded");
  await app.press("role:button[Collapse Projects]");
  await app.waitUntil(() => !app.shows("text:Design"));
  await app.press("role:button[Expand Projects]");
  await app.waitFor("text:API");
  await app.press("role:button[Collapse all rows]");
  await app.waitFor("text:All folders collapsed");
  await app.press("role:button[Expand all rows]");
  await app.waitFor("text:API");
});

test("tree controls move to the next data column and keep the nested action independent", async () => {
  const app = await open("../../tree-state", { locale: "en" });
  const toggle = "role:button[Expand Docs]";
  await app.waitFor(toggle);
  const project = app.layout("role:button[Collapse Projects]")!;
  expect(Math.round(app.layout(toggle)!.x - project.x)).toBe(16);
  await app.press("role:button[Hide folder column]");
  await app.waitUntil(() => {
    const control = app.layout(toggle);
    return !!control && control.x < project.x && !app.shows("text:Folder");
  });
  await app.press("role:button[Toggle review]");
  await app.waitFor("role:image[In review]");
  await app.waitFor(toggle);
  await app.press(toggle);
  await app.waitFor("role:button[Collapse Docs]");
  await app.press("role:button[Show folder column]");
  await app.waitFor("text:Folder");
  await app.press("text:1");
  await app.waitFor("role:button[Expand Projects]");
});

test("a keyboard user can open and close the same branch without tabbing again", async () => {
  const app = await open("../../tree-state", { platform: "macos", locale: "en", width: 900, height: 700 });
  await app.waitFor("role:button[Expand Docs]");
  // Column visibility, bulk disclosure, Projects, then Docs.
  for (let i = 0; i < 4; i++) await app.keyboard.press("tab");
  await app.keyboard.press("return");
  await app.waitFor("role:button[Collapse Docs]");
  await app.waitFor("text:API");
  await app.keyboard.press("space");
  await app.waitFor("role:button[Expand Docs]");
  await app.waitUntil(() => !app.shows("text:API"));
});

test("local sorting follows the current locale, numeric text, and a hoisted sort plugin", async () => {
  const app = await open("../../sort-state", { locale: "sv-SE", localeSettings: { languages: ["sv-SE"] } });
  async function rowOrder(...names: string[]) {
    await app.waitUntil(() => {
      const positions = names.map(name => app.layout("text:" + name)?.y);
      return positions.every((y, i) => y !== undefined && (i === 0 || positions[i - 1]! < y));
    });
  }
  const header = "role:button[Name]";
  await app.waitFor(header);
  await rowOrder("file2", "file10", "z", "ä");
  await app.press("role:button[Deutsch]");
  await rowOrder("ä", "file2", "file10", "z");
  await app.press(header);
  await rowOrder("z", "file10", "file2", "ä");
  await app.press(header);
  await rowOrder("z", "file10", "ä", "file2");
  await app.press("role:button[Size]");
  await rowOrder("file10", "file2", "z", "ä");
});

test("table context follows the nearest table and stops at a dialog or popover", async () => {
  const app = await open("../../context", { locale: "en" });
  const nested = "text:Nested: balanced / rows / false / false / middle / truncate";
  await app.waitFor("text:Outside: none");
  await app.waitFor("text:Provided: compact / none / false / true / bottom / truncate");
  await app.waitFor("text:Cleared: none");
  await app.waitFor("text:Windowed: balanced / rows / false / false / middle / truncate");
  await app.waitFor("text:Cell: compact / grid / true / true / top / wrap");
  await app.waitFor(nested);
  await app.press("role:button[Count 0]");
  await app.waitFor("text:Snapshot: compact / 6");
  await app.press("role:button[Change density]");
  await app.waitFor("text:Snapshot: spacious / 6");
  await app.waitFor("text:Counter density: spacious");
  await app.waitFor("role:button[Count 1]");
  await app.waitFor("text:Provided: none");
  await app.waitFor("text:Cell: spacious / grid / true / true / top / wrap");
  await app.waitFor(nested);
  await app.press("role:button[Change density]");
  await app.waitFor("text:Provided: compact / none / false / true / bottom / truncate");
  await app.waitFor("role:button[Count 1]");
  await app.press("role:button[Change density]");
  await app.press("role:button[Show dialog]");
  await app.waitFor("text:Dialog: none");
  await app.press("role:button[Close dialog]");
  await app.press("role:button[Show popup]");
  await app.waitFor("text:Popup: none");
  await app.waitFor("text:Anchor: spacious / grid / true / true / top / wrap");
});

test("group headers span the row, isolate cell renderers, and keep controlled groups collapsed", async () => {
  const app = await open("../../grouped", { platform: "macos", locale: "en", width: 700, height: 650 });
  const core = "role:button[Collapse group Core]";
  await app.waitFor(core);
  expect(app.layout("role:button[Collapse group Infra]")!.y < app.layout(core)!.y).toBe(true);
  await app.waitFor("text:Ada");
  await app.press(core);
  await app.waitFor("role:button[Expand group Core]");
  expect(app.shows("text:Ada")).toBe(false);
  await app.press("role:button[Add member]");
  await app.waitFor("text:(3)");
  expect(app.shows("text:Bea")).toBe(false);
  await app.press("text:(3)");
  await app.waitFor("text:Bea");
  await app.press("role:button[Change headings]");
  await app.waitFor("text:Core · 3 open");
  await app.press(core);
  await app.waitFor("text:Core · 3 closed");
  await app.press("role:button[Change headings]");
  await app.waitFor("text:(3)");
  await app.waitFor("role:button[Expand group Core]");
  await app.press("role:button[Clear data]");
  await app.waitFor("text:No data");
});

test("keyboard focus stays on the group disclosure as its member rows leave and return", async () => {
  const app = await open("../../grouped", { platform: "macos", locale: "en", width: 700, height: 650 });
  await app.waitFor("text:Ada");
  // Three sample commands, the scroll region, then the first group.
  for (let i = 0; i < 5; i++) await app.keyboard.press("tab");
  await app.keyboard.press("return");
  await app.waitFor("role:button[Expand group Infra]");
  expect(app.shows("text:Lin")).toBe(false);
  await app.keyboard.press("space");
  await app.waitFor("role:button[Collapse group Infra]");
  await app.waitFor("text:Lin");
});

test("flat table loading shares a latch, allows manual retry, and preserves caller data", async () => {
  const app = await open("../../infinite", { platform: "macos", locale: "en", width: 700, height: 650 });
  const load = "role:button[Load more]";
  await app.waitFor("text:Requests 1");
  expect(app.shows("text:No data")).toBe(false);
  await app.press(load);
  await app.waitFor("text:Requests 1");
  await app.press("role:button[Reject batch]");
  await app.waitFor("text:No data");
  await app.press(load);
  await app.waitFor("text:Requests 2");
  await app.press("role:button[Toggle external loading]");
  await app.press("role:button[Resolve batch]");
  await app.waitFor("text:Batch 2");
  await app.press(load);
  await app.waitFor("text:Requests 2");
  await app.press("role:button[Toggle external loading]");
  await app.waitFor("text:Requests 3");
  await app.press("role:button[Finish]");
  await app.waitUntil(() => !app.shows(load));
  await app.waitFor("text:Batch 2");
});

test("windowed table loading waits until the last row is in reach", async () => {
  const app = await open("../../infinite", { platform: "macos", locale: "en", width: 700, height: 650 });
  await app.waitFor("text:Requests 1");
  await app.press("role:button[Show history]");
  await app.waitFor("text:History 1");
  await app.press("role:button[Resolve batch]");
  expect(app.shows("text:History 60")).toBe(false);
  await app.waitFor("text:Requests 1");
  await app.scroll("text:History 1", 4000);
  await app.waitFor("text:History 60");
  await app.waitFor("text:Requests 2");
});

test("visible table end rearms after each immediately resolved short batch", async () => {
  const app = await open("../../../../../tests/e2e/fixtures/TableFirstBatch.tsx",
    { platform: "macos", locale: "en", width: 600, height: 480 });
  await app.waitFor("text:Waiting for rows");
  await app.press("role:button[Enable loading]");
  await app.waitFor("text:Third row");
  expect(app.shows("role:button[Load more]")).toBe(false);
});

test("row details keep keyboard focus and respect controlled keys and eligibility", async () => {
  const app = await open("../../row-expansion", { platform: "macos", locale: "en", width: 700, height: 600 });
  const toggle = "role:button[Expand Design]";
  await app.waitFor(toggle);
  expect(app.shows("text:Owner: Bea")).toBe(false);
  await app.keyboard.press("tab");
  await app.keyboard.press("return");
  await app.waitFor("text:Owner: Ada");
  await app.keyboard.press("space");
  await app.waitFor(toggle);
  await app.waitUntil(() => !app.shows("text:Owner: Ada"));
  await app.rightClick("text:Design");
  await app.waitFor("role:menuitem[Expand row]");
  await app.press("role:menuitem[Expand row]");
  await app.waitFor("text:Owner: Ada");
  await app.rightClick("text:Design");
  await app.press("role:menuitem[Collapse row]");
  await app.waitFor(toggle);
  await app.press("role:button[Toggle row clicks]");
  await app.press("text:Design");
  await app.waitFor("role:button[Collapse Design]");
  await app.press("role:button[Review Design]");
  await app.waitFor("text:Reviews: 1");
  await app.waitFor("text:Owner: Ada");
  await app.press("role:button[Expand row]");
  await app.waitFor("text:Owner: Lin");
  await app.press("role:button[Toggle Docs access]");
  await app.waitUntil(() => !app.shows("text:Owner: Lin"));
  await app.press("role:button[Toggle Docs access]");
  await app.waitFor("text:Owner: Lin");
  await app.press("role:button[Collapse all]");
  await app.waitUntil(() => !app.shows("text:Owner: Ada") && !app.shows("text:Owner: Lin"));
});

test("column resize commits the rendered widths and retains keyboard focus", async () => {
  const app = await open("../../column-resize", { platform: "macos", locale: "en", width: 700, height: 420 });
  const handle = "role:adjustable[Resize column Project]";
  await app.waitFor(handle);
  await app.keyboard.press("tab");
  await app.keyboard.press("right");
  await app.waitFor("text:Commits 1");
  await app.waitUntil(() => app.layout("role:columnheader[Project]")?.width === 130);
  await app.keyboard.press("shift+right");
  await app.waitUntil(() => app.layout("role:columnheader[Project]")?.width === 180);
  await app.keyboard.press("home");
  await app.waitUntil(() => app.layout("role:columnheader[Project]")?.width === 120);
  await app.press("role:button[Restore widths]");
  await app.waitUntil(() => app.layout("role:columnheader[Project]")?.width === 150);
  await app.drag(handle, {x: 25, y: 0});
  await app.waitFor("text:Commits 4");
  await app.waitUntil(() => Math.abs(app.layout("role:columnheader[Project]")!.width - 175) < 1);
});

test("installed plugin slots precede custom transforms in both table entry points", async () => {
  const app = await open("../../../../../tests/e2e/fixtures/TablePluginOrder.tsx", {locale: "en"});
  await app.waitFor("role:columnheader[Assigned reviewer]");
  await app.waitFor("text:Ada");
  await app.waitFor("role:table[Native order] >> text:#");
  await app.press("role:button[Reverse custom plugins]");
  await app.waitFor("role:columnheader[Reviewer]");
  await app.press("role:button[Reverse custom plugins]");
  await app.waitFor("role:columnheader[Assigned reviewer]");
  await app.press("role:button[Insert row index between transforms]");
  await app.waitFor("role:columnheader[Indexed reviewer]");
  await app.press("role:button[Check invalid plugin]");
  await app.waitFor("role:table[Native order] >> role:columnheader[owner]");
});

test("table filters buffer popover edits and update rows immediately in inline mode", async () => {
  const app = await open("../../../../../docs/examples/table/filtering/App.tsx", {locale: "en"});
  const project = "role:button[Filter Project]";
  const input = "role:textbox[Filter Project]";
  await app.waitFor(project);
  await app.press(project);
  await app.waitFor(input);
  await app.type(input, "Doc");
  await app.waitFor("text:2 matching projects");
  await app.press("role:button[Apply]");
  await app.waitFor("text:1 matching projects");
  await app.waitFor("role:cell[Docs]");
  await app.press(project);
  await app.press("role:button[Reset]");
  await app.waitFor("text:2 matching projects");
  await app.press("role:button[Inline]");
  await app.type(input, "Des");
  await app.waitFor("text:1 matching projects");
  await app.waitFor("role:cell[Design]");
});

test("changing a filter field's default operator replaces the editor and preserves typed values", async () => {
  const app = await open("../../../../../tests/e2e/fixtures/TableFilterOperators.tsx", {locale: "en"});
  const next = "role:button[Next operator]";
  await app.waitFor("text:Value = 2");
  await app.press(next);
  await app.waitFor("text:integer");
  await app.waitFor("text:Value = null");
  await app.waitFor("role:spinbutton[Filter Value]");
  await app.type("role:spinbutton[Filter Value]", "7");
  await app.waitFor("text:Value = 7");
  await app.press(next);
  await app.waitFor("role:combobox[Filter Value]");
  await app.press("role:combobox[Filter Value]");
  await app.press("role:option[Design]");
  await app.waitFor('text:Value = ["design"]');
});

test("row detail artwork follows the nearest theme while hidden toggles remain operable", async () => {
  const app = await open("../../../../../tests/e2e/fixtures/TableDetailIcons.tsx", {locale: "en", width: 600, height: 750});
  await app.waitFor("role:button[Expand Design] >> id:chevron-sm");
  await app.press("role:button[Expand Design]");
  await app.waitFor("role:button[Collapse Design] >> id:menu-lg-filled");
  await app.waitFor("text:Details of Design");
  await app.press("role:button[Expand Archive]");
  await app.waitFor("text:Details of Archive");
  expect(app.accessibility("role:button[Collapse Archive]")?.expanded).toBe(true);
  await app.press("role:button[Switch outer theme]");
  await app.waitUntil(() => !app.shows("id:menu-lg-filled"));
  await app.press("role:button[Switch outer theme]");
  await app.waitFor("id:menu-lg-filled");
});

test("the root and Table entries convert the same ordered PowerSearch filters", async () => {
  const app = await open("../../../../../tests/e2e/fixtures/TableSearchFilters.tsx");
  await app.waitFor("text:Table filter conversion passed");
});

test("column settings transform original columns and reorder controlled tables", async () => {
  const app = await open("../../../../../tests/e2e/fixtures/TableColumnSettings.tsx");
  await app.waitFor("text:Shared column settings");
  await app.waitFor("text:Direct columns Owner, Second owner, Project");
  const owner = "role:table[Root column settings] >> role:columnheader[Owner]";
  await app.waitFor(owner);
  await app.press("role:button[Change columns]");
  await app.waitFor("text:Direct columns Project");
  await app.waitUntil(() => !app.shows(owner));
  await app.press("role:button[Change columns]");
  await app.waitFor(owner);
  await app.waitFor("text:Direct columns Owner, Second owner, Project");
  await app.press("role:button[Swap root plugin]");
  const project = "role:table[Root column settings] >> role:columnheader[Project]";
  await app.waitUntil(() => !app.shows(project));
  await app.press("role:button[Change columns]");
  await app.waitFor("text:Direct columns Project");
  await app.waitFor(owner);
  await app.press("role:button[Swap root plugin]");
  await app.waitFor(project);
  await app.waitUntil(() => !app.shows(owner));
  await app.press("role:button[Mount root table]");
  await app.waitUntil(() => !app.shows("role:table[Root column settings]"));
  await app.press("role:button[Change columns]");
  await app.press("role:button[Mount root table]");
  await app.waitFor(owner);
  await app.press("role:button[Override transform]");
  await app.waitFor("role:table[Root column settings] >> role:columnheader[Custom owner]");
  await app.waitFor("role:table[Column settings] >> role:columnheader[Custom owner]");
});

test("custom column plugins preserve the caller's arrays and objects in both Table entries", async () => {
  const app = await open("../../../../../tests/e2e/fixtures/TablePluginColumns.tsx", {locale: "en"});
  for (const header of ["Original", "Replacement", "Indexed Replacement", "Empty", "Generated", "Original"]) {
    for (const label of ["Root columns", "Subpath columns"]) {
      await app.waitFor(`role:table[${label}] >> role:columnheader[${header}]`);
    }
    await app.press("role:button[Next columns]");
  }
  await app.press("role:button[Change header]");
  await app.waitFor("role:table[Reactive columns] >> role:columnheader[Updated header]");
});

test("column settings state operations read the current configuration and notify its callback", async () => {
  const app = await open("../../../../../tests/e2e/fixtures/TableColumnSettingsState.tsx", {locale:"en"});
  const owner = "role:table[Controlled columns] >> role:columnheader[Owner]";
  await app.waitFor("text:Active id,owner");
  await app.press("role:button[Toggle owner]");
  await app.waitUntil(() => !app.shows(owner));
  await app.press("role:button[Change config]");
  await app.waitFor("text:Owner required");
  await app.waitFor(owner);
  await app.press("role:button[Toggle owner]");
  await app.waitFor("text:Callback initial");
  await app.press("role:button[Apply empty selection]");
  await app.waitFor("text:Callback replacement");
  await app.waitFor("text:Active id,owner");
  await app.waitFor("role:table[Controlled columns] >> role:columnheader[Project]");
});

test("row index transforms retain the same column and follow rendered positions", async () => {
  const app = await open("../../../../../tests/e2e/fixtures/TableRowIndexPlugin.tsx", {locale:"en"});
  await app.waitFor("text:43");
  for (const table of ["Native ordinal", "Installed ordinal"]) {
    await app.waitFor(`role:table[${table}] >> role:cell[Alpha]`);
  }
  await app.press("role:button[Reorder projects]");
  await app.waitFor("role:table[Installed ordinal] >> role:cell[Gamma]");
  await app.press("role:button[Read mounted ordinal]");
  await app.waitFor("role:group[Mounted number] >> text:3");
  await app.waitFor("role:table[Windowed ordinal] >> role:cell[Entry 0]");
});

test("mounted row numbers follow reference order and replacement keys", async () => {
  const app = await open("../../../../../tests/e2e/fixtures/TableRowIndexReference.tsx", {locale: "en"});
  function cells(node: AccessibilityNode): string[] {
    return node.role === "cell" ? [node.name] : node.children.flatMap(cells);
  }
  const expected = [["1", "2"], ["2", "1"], ["", ""], ["2", "1"], ["2", "2"], ["", ""], ["1", "2"], ["1", "2"]];
  for (const [step, [alpha, beta]] of expected.entries()) {
    if (step > 0) await app.press("role:button[Change reference]");
    for (const table of ["Root reference", "Subpath reference", "Transformed reference"]) {
      const names = step === 6 && table === "Transformed reference" ? ["", "Alpha", "", "Beta"] : [alpha, "Alpha", beta, "Beta"];
      await app.waitUntil(() => {
        const tree = app.accessibility(`role:table[${table}]`);
        return !!tree && cells(tree).join("|") === names.join("|");
      });
    }
  }
  const window = "role:table[Window reference]";
  await app.waitFor(window + " >> role:cell[Entry 0]");
  expect(app.count(window + " >> role:row") < 81).toBe(true);
  await app.press("role:button[Change numbering]");
  for (const table of ["Root reference", "Subpath reference", "Transformed reference"]) {
    await app.waitFor(`role:table[${table}] >> role:columnheader[Rank]`);
    await app.waitUntil(() => cells(app.accessibility(`role:table[${table}]`)!).join("|") === "10|Alpha|11|Beta");
  }
  await app.waitUntil(() => app.count(window + " >> role:row") === 81);
  await app.press("role:button[Change numbering]");
  await app.waitUntil(() => !app.shows(window + " >> role:cell[Entry 79]"));
  await app.waitFor(window + " >> role:cell[1]");
});

test("root table context updates appearance without resetting its stateful child", async () => {
  const app = await open("../../../../../tests/e2e/fixtures/TableContextReader.tsx", {locale: "en"});
  const fields = "dividers,hasHover,isStriped,textOverflow,verticalAlign";
  await app.waitFor("text:Snapshot compact " + fields);
  await app.press("role:button[Count 0]");
  await app.waitFor("role:button[Count 1]");
  await app.press("role:button[Toggle density]");
  await app.waitFor("text:Density spacious");
  await app.waitFor("text:Snapshot spacious " + fields);
  await app.waitFor("role:button[Count 1]");
  await app.press("role:button[Toggle provider]");
  await app.waitFor("text:Outside table");
  await app.waitFor("text:Null snapshot");
  await app.press("role:button[Toggle provider]");
  await app.press("role:button[Replace reader]");
  await app.waitFor("text:Replacement spacious");
  await app.press("role:button[Toggle density]");
  await app.waitFor("text:Replacement compact");
});

test("the installed root exports the Table hooks and retains their column identities", async () => {
  const app = await open("../../../../../tests/e2e/fixtures/TablePackage.tsx", {locale: "en"});
  await app.waitFor("text:13");
  const firstRow = "role:table[Package projects] >> role:row >> nth=1";
  await app.waitFor(firstRow + " >> role:cell[Alpha]");
  await app.press("role:button[Reverse projects]");
  await app.waitFor(firstRow + " >> role:cell[Beta]");
});
