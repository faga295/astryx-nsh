import { expect, test } from "vitest";
import { commands, page, userEvent } from "vitest/browser";
import { openSite, pagePoint, siteUrl } from "./browser.js";
import themeSample from "../../../examples/theme/App.tsx?raw";
import focusSample from "../../../tests/fixtures/ButtonFocusRepro.tsx?raw";

async function clickBackdrop(frame, modal) {
  const dialog = modal.element();
  const bounds = dialog.getBoundingClientRect();
  const x = Math.max(bounds.x, 0) + 4;
  const y = Math.max(bounds.y, 0) + 4;
  expect(
    dialog.contains(dialog.ownerDocument.elementFromPoint(x, y)),
    "The click must land within the modal layer",
  ).toBeTruthy();
  await userEvent.pointer({ coords: pagePoint(frame, x, y), keys: "[MouseLeft]" });
}

test("Editing, resetting and switching examples preserves the right draft", async () => {
  const { frame, site } = await openSite();
  const source = site.locator("#source");
  const stage = site.locator("#stage");
  const run = site.locator("#run");
  const reset = site.locator("#reset");
  const error = site.locator("#error");
  const add = stage.getByRole("button", { name: "Add" });
  await expect.element(add, { timeout: 30000 }).toBeVisible();
  const initial = source.element().value;
  const edited = initial.replaceAll("count() + 1", "count() + 2");
  expect(edited).not.toBe(initial);
  await source.fill(edited);
  await run.click();
  await expect.element(run).toBeEnabled();
  await add.click();
  await add.click();
  await expect.element(stage).toMatchTextContent("Count: 4");
  const broken =
    edited +
    `
const = ;`;
  await source.fill(broken);
  await run.click();
  await expect.element(error).toMatchTextContent("Unexpected token");
  await expect.element(source).toHaveValue(broken);
  await source.fill(edited);
  await run.click();
  await expect.element(error).not.toBeVisible();
  await add.click();
  await expect.element(stage).toMatchTextContent("Count: 2");
  await reset.click();
  await expect.element(source).toHaveValue(initial);
  await add.click();
  await expect.element(stage).toMatchTextContent("Count: 1");
  await source.fill(edited);
  await site.getByRole("link", { name: "English", exact: true }).click();
  await expect.poll(() => frame.contentWindow.location.href).toBe(new URL("en/", siteUrl).href);
  await expect.poll(() => frame.contentDocument.title).toBe("Button · Astryx NSH");
  await expect.element(source).toHaveValue(edited);
  await expect.element(site.locator("#article")).toMatchTextContent("ButtonProps");
  await site.getByRole("link", { name: "Open in Playground" }).click();
  await expect.element(source).toHaveValue(initial);
  await expect.element(add).toBeVisible();
  await site.locator("#nav").getByRole("link", { name: "Playground" }).click();
  await expect.element(stage).toMatchTextContent("Hello, Astryx.");
  const picker = site.getByRole("combobox", { name: "Example" });
  await expect.element(picker).toHaveValue("Blank");
  await picker.selectOptions("Button");
  await expect.element(source).toHaveValue(initial);
  await expect.element(add).toBeVisible();
  await source.fill(edited);
  await picker.selectOptions("CheckboxInput");
  await expect.element(stage.getByRole("checkbox", { name: "Notifications" })).toBeVisible();
  await picker.selectOptions("Button");
  await expect.element(source).toHaveValue(edited);
  await expect.element(add).toBeVisible();
  await add.click();
  await expect.element(stage).toMatchTextContent("Count: 2");
  const reloaded = new Promise((resolve) =>
    frame.addEventListener("load", resolve, { once: true }),
  );
  frame.contentWindow.location.reload();
  await reloaded;
  await expect.element(picker).toHaveValue("Button");
  await expect.element(add).toBeVisible();
  await source.fill(edited);
  await site.getByRole("link", { name: "中文", exact: true }).click();
  await expect
    .poll(() => frame.contentWindow.location.href)
    .toBe(new URL("playground/?sample=Button", siteUrl).href);
  await expect.element(source).toHaveValue(edited);
  await expect.element(site.getByRole("combobox", { name: "示例" })).toHaveValue("Button");
  await site.getByRole("link", { name: "English", exact: true }).click();
  await expect
    .poll(() => frame.contentWindow.location.href)
    .toBe(new URL("en/playground/?sample=Button", siteUrl).href);
  await expect.element(source).toHaveValue(edited);
});

test("List rows support keyboard navigation and bilingual examples", async () => {
  const { frame, site } = await openSite("en/playground/?sample=Button");
  const stage = site.locator("#stage");
  const source = site.locator("#source");
  await site.locator("#nav").getByRole("link", { name: "List", exact: true }).click();
  const workspace = stage.getByRole("list", { name: "Workspace" });
  const steps = stage.getByRole("list", { name: "Setup steps" });
  const overview = workspace.getByRole("button", { name: "Overview" });
  const members = workspace.getByRole("button", { name: "Members" });
  const reports = workspace.getByRole("link", { name: "Reports" });
  await expect.poll(() => workspace.getByRole("listitem").elements().length).toBe(3);
  await expect.poll(() => steps.getByRole("listitem").elements().length).toBe(2);
  await expect.element(steps.getByRole("listitem").nth(0)).toMatchTextContent("2.");
  await expect.element(steps.getByRole("listitem").nth(1)).toMatchTextContent("3.");
  const workspaceRows = workspace.getByRole("listitem");
  const divider = workspaceRows.nth(0).locator(":scope > .nsh-border");
  await expect.poll(() => getComputedStyle(divider.element()).borderBottomWidth).toBe("1px");
  await expect
    .element(workspaceRows.nth(2).locator(":scope > .nsh-border"))
    .not.toBeInTheDocument();
  await expect.element(overview).toHaveAccessibleDescription("Activity and recent files");
  await expect.element(overview).toHaveAttribute("aria-current", "true");
  await expect.element(members).toHaveAttribute("aria-disabled", "true");
  await expect.element(reports).toHaveAttribute("href", "/reports");
  await expect.element(reports).toMatchTextContent("New");
  await members.click({ force: true });
  await expect.element(stage).toMatchTextContent("Opened: Overview (0)");
  await expect.element(source).toBeEnabled();
  await expect.element(source).not.toHaveAttribute("readonly");
  (await source.findElement()).focus();
  await userEvent.tab();
  await expect.element(overview).toHaveFocus();
  await expect.element(overview).toHaveStyle({ "outline-width": "2px" });
  await userEvent.keyboard("{Enter}");
  await expect.element(stage).toMatchTextContent("Opened: Overview (1)");
  await userEvent.tab();
  await expect.element(reports).toHaveFocus();
  await userEvent.keyboard(" ");
  await expect.element(stage).toMatchTextContent("Opened: Reports (2)");
  await expect.element(reports).toHaveAttribute("aria-current", "true");
  await expect.element(reports).toHaveFocus();
  await userEvent.tab();
  await expect.element(site.getByRole("link", { name: "Open in Playground" })).toHaveFocus();
  await userEvent.tab({ shift: true });
  await expect.element(reports).toHaveFocus();
  await userEvent.tab({ shift: true });
  await expect.element(overview).toHaveFocus();
  await reports.click();
  await expect.element(stage).toMatchTextContent("Opened: Reports (3)");
  const article = site.locator("#article");
  await expect.element(article).toMatchTextContent("ListProps");
  await expect.element(article).toMatchTextContent("ListItemProps");
  await expect.element(article).toMatchTextContent("pub fn scene()");
  await site.getByRole("link", { name: "中文", exact: true }).click();
  await expect.poll(() => frame.contentWindow.location.href).toBe(new URL("list/", siteUrl).href);
  await expect.element(article).toMatchTextContent("用 Tab 和 Shift+Tab");
  await site.getByRole("link", { name: "在 Playground 中打开" }).click();
  await expect
    .poll(() => frame.contentWindow.location.href)
    .toBe(new URL("playground/?sample=List", siteUrl).href);
  await expect.element(site.getByRole("combobox", { name: "示例" })).toHaveValue("List");
  await expect.element(overview).toBeVisible();
  await site.getByRole("link", { name: "English", exact: true }).click();
  await expect
    .poll(() => frame.contentWindow.location.href)
    .toBe(new URL("en/playground/?sample=List", siteUrl).href);
});

test("Checkbox and Dialog handle keyboard selection, dismissal and focus return", async () => {
  const { frame, site } = await openSite("en/playground/?sample=List");
  const stage = site.locator("#stage");
  const source = site.locator("#source");
  const run = site.locator("#run");
  await site.locator("#nav").getByRole("link", { name: "CheckboxInput" }).click();
  const checkbox = stage.getByRole("checkbox", { name: "Notifications" });
  (await checkbox.findElement()).focus();
  await userEvent.keyboard(" ");
  await expect.element(checkbox).toBeChecked();
  await expect.element(stage).toMatchTextContent("On");
  const mixed = stage.getByRole("checkbox", { name: "Select all files" });
  await expect.element(mixed).toHaveAttribute("aria-checked", "mixed");
  expect(mixed.element().getBoundingClientRect().height).toBe(20);
  expect(checkbox.element().getBoundingClientRect().height).toBe(24);
  await mixed.getByText("Select all files", { exact: true }).click();
  await expect.element(mixed).toBeChecked();
  await expect
    .element(stage.getByRole("checkbox", { name: "Required by your organization" }))
    .toHaveAttribute("aria-disabled", "true");
  await site.locator("#nav").getByRole("link", { name: "Dialog" }).click();
  const opener = stage.getByRole("button", { name: "Settings" });
  (await opener.findElement()).focus();
  await userEvent.keyboard("{Enter}");
  const modal = site.getByRole("dialog", { name: "Preferences" });
  await expect.element(modal).toBeVisible();
  const option = modal.getByRole("checkbox", { name: "Notifications" });
  (await option.findElement()).focus();
  await userEvent.tab({ shift: true });
  await expect.element(modal.getByRole("button", { name: "Save", exact: true })).toHaveFocus();
  await userEvent.tab();
  await expect.element(option).toHaveFocus();
  await userEvent.keyboard(" ");
  await expect.element(option).toBeChecked();
  await modal.getByRole("button", { name: "Save", exact: true }).click();
  await expect.element(modal).not.toBeInTheDocument();
  await expect.element(stage).toMatchTextContent("Notifications on");
  await expect.element(opener).toHaveFocus();
  await userEvent.keyboard("{Enter}");
  await expect.element(modal).toBeVisible();
  await option.click();
  await userEvent.keyboard("{Escape}");
  await expect.element(opener).toHaveFocus();
  await expect.element(stage).toMatchTextContent("Notifications on");
  await opener.click();
  await expect.element(modal).toBeVisible();
  await clickBackdrop(frame, modal);
  await expect.element(modal).not.toBeInTheDocument();
  const dialogSource = source.element().value;
  expect(
    dialogSource.includes("isOpen={open()}") && dialogSource.includes('<Button label="Save"'),
  ).toBeTruthy();
  // The built-in title stays above the scrolling content of a tall dialog.
  const tallDialog = dialogSource
    .replace('<DialogHeader title="Preferences" />', "")
    .replace("<Dialog\n", '<Dialog title="Preferences"\n')
    .replaceAll('label="Settings"', 'label="Review settings"')
    .replaceAll("isOpen={open()}", "isOpen={open()} dismissOnBackdrop={false}")
    .replaceAll(
      '<Button label="Save"',
      `<View class="h-80"><Text>Preference details</Text></View>
        <Button label="Save"`,
    );
  await page.viewport(640, 380);
  await source.fill(tallDialog);
  await run.click();
  const reviewer = stage.getByRole("button", { name: "Review settings" });
  await expect.element(reviewer).toBeVisible();
  (await reviewer.findElement()).focus();
  await userEvent.keyboard("{Enter}");
  await expect.element(modal).toBeVisible();
  const heading = modal.getByText("Preferences", { exact: true });
  const titleTop =
    heading.element().getBoundingClientRect().y - modal.element().getBoundingClientRect().y;
  await clickBackdrop(frame, modal);
  await expect.element(modal).toBeVisible();
  await option.click();
  await expect.element(modal).toBeVisible();
  const saveAtEnd = modal.getByRole("button", { name: "Save", exact: true });
  saveAtEnd.element().scrollIntoView({ block: "nearest" });
  await expect.element(saveAtEnd).toBeInViewport();
  expect(
    heading.element().getBoundingClientRect().y - modal.element().getBoundingClientRect().y,
  ).toBe(titleTop);
  await saveAtEnd.click();
  await expect.element(modal).not.toBeInTheDocument();
  await expect.element(reviewer).toHaveFocus();
  await userEvent.keyboard("{Enter}");
  await expect.element(modal).toBeVisible();
  await userEvent.keyboard("{Escape}");
  await expect.element(modal).not.toBeInTheDocument();
  await expect.element(reviewer).toHaveFocus();
  await page.viewport(1380, 900);
});

test("Button actions preserve loading, focus and theme behavior", async () => {
  const { frame, site } = await openSite("en/dialog/");
  const stage = site.locator("#stage");
  const source = site.locator("#source");
  const run = site.locator("#run");
  const reset = site.locator("#reset");
  const add = stage.getByRole("button", { name: "Add" });
  await site.locator("#nav").getByRole("link", { name: "Button" }).click();
  await expect.element(add).toBeVisible();
  await expect.element(add).toHaveStyle({ "background-color": "rgb(27, 27, 27)" });
  const more = stage.getByRole("button", { name: "More actions" });
  const destructive = stage.getByRole("button", { name: "Delete" });
  const disabled = stage.getByRole("button", { name: "Unavailable" });
  await expect.element(disabled).toHaveAttribute("aria-disabled", "true");
  expect(
    more.element().getBoundingClientRect().width ===
      more.element().getBoundingClientRect().height &&
      more.element().getBoundingClientRect().height === 32,
  ).toBeTruthy();
  await expect.element(more).toHaveStyle({ "background-color": "rgba(0, 0, 0, 0)" });
  await more.hover();
  await expect.element(more).toHaveStyle({ "background-color": "rgba(0, 0, 0, 0.05)" });
  await userEvent.pointer({ target: more, keys: "[MouseLeft>]" });
  await expect.element(more).toHaveStyle({ "background-color": "rgba(0, 0, 0, 0.1)" });
  await userEvent.pointer("[/MouseLeft]");
  await expect.element(destructive).toHaveStyle({ "background-color": "rgb(255, 196, 190)" });
  await expect
    .element(destructive.getByText("Delete", { exact: true }))
    .toHaveStyle({ color: "rgb(118, 0, 12)" });
  (await add.findElement()).focus();
  await userEvent.tab();
  await expect.element(more).toHaveFocus();
  await userEvent.tab();
  await expect.element(destructive).toHaveFocus();
  await expect.element(destructive).toHaveStyle({ "outline-color": "rgb(201, 48, 58)" });
  const save = stage.getByRole("button", { name: "Save", exact: true });
  (await save.findElement()).focus();
  const width = save.element().getBoundingClientRect().width;
  await userEvent.keyboard("{Enter}");
  await expect.element(save).toHaveAttribute("aria-busy", "true");
  await expect
    .element(stage.locator("[aria-live=polite]"))
    .toMatchTextContent(/^(Loading|正在加载)$/);
  await expect.element(save).toHaveFocus();
  expect(save.element().getBoundingClientRect().width).toBe(width);
  await userEvent.keyboard(" ");
  await expect.element(stage).toMatchTextContent("Saves: 1");
  await expect.element(save).not.toHaveAttribute("aria-busy", "true");
  await userEvent.keyboard("{Enter}");
  await expect.element(stage).toMatchTextContent("Saves: 2");
  const restart = stage.getByRole("button", { name: "Restart request" });
  (await restart.findElement()).focus();
  await userEvent.keyboard("{Enter}");
  await expect.element(restart).toHaveAttribute("aria-busy", "true");
  await expect.element(restart).toHaveFocus();
  await userEvent.keyboard(" ");
  await expect.element(stage).toMatchTextContent("Requests: 2");
  await restart.click();
  await expect.element(stage).toMatchTextContent("Requests: 3");
  await stage.getByRole("button", { name: "Finish request" }).click();
  await expect.element(restart).not.toHaveAttribute("aria-busy", "true");
  const archive = stage.getByRole("button", { name: "Archive three selected items" });
  await expect.element(archive).toMatchTextContent("↓");
  await expect.element(archive).toMatchTextContent("Archive");
  await expect.element(archive).toMatchTextContent("3");
  const invitation = "Send invitations to all reviewers";
  const narrow = stage.getByRole("button", { name: invitation });
  await expect.element(narrow).toHaveStyle({ width: "144px" });
  const narrowButton = narrow.element();
  expect(narrowButton.scrollWidth, "The label must fit within the button").toBeLessThanOrEqual(
    narrowButton.clientWidth,
  );
  await expect.element(narrow).toMatchTextContent(/…$/);
  const fullLabel = stage.getByText(invitation, { exact: true });
  await expect.element(fullLabel).not.toBeInTheDocument();
  (await archive.findElement()).focus();
  await userEvent.tab();
  await expect.element(narrow).toHaveFocus();
  await expect.element(fullLabel).toBeVisible();
  await userEvent.keyboard("{Escape}");
  await expect.element(fullLabel).not.toBeInTheDocument();
  const link = stage.getByRole("link", { name: "View documentation" });
  await expect.element(link).toHaveAttribute("href", "/guide");
  await link.click();
  await expect.element(stage).toMatchTextContent("Open: /guide");
  const initial = source.element().value;
  const linkedSave = initial.replaceAll(
    "onClick={() => destination.set(guidePath)}",
    "clickAction={save}",
  );
  expect(linkedSave).not.toBe(initial);
  await source.fill(linkedSave);
  await run.click();
  await expect.element(link).toHaveAttribute("href", "/guide");
  (await narrow.findElement()).focus();
  await userEvent.tab();
  await expect.element(link).toHaveFocus();
  await userEvent.keyboard("{Enter}");
  await expect.element(link).toHaveAttribute("aria-busy", "true");
  await expect.element(link).toHaveFocus();
  expect(link.element().getAttribute("href")).toBe(null);
  await userEvent.keyboard(" ");
  await expect.element(stage).toMatchTextContent("Saves: 1");
  await expect.element(link).toHaveAttribute("href", "/guide");
  await expect.element(link).toHaveFocus();
  const disabledRestart = initial
    .replaceAll('label="Restart request"', 'label="Restart until disabled"')
    .replaceAll("isLoading={requesting()}", "isLoading={requesting()} isDisabled={requesting()}");
  expect(disabledRestart).not.toBe(initial);
  await source.fill(disabledRestart);
  await run.click();
  const disabledWhenBusy = stage.getByRole("button", { name: "Restart until disabled" });
  await expect.element(disabledWhenBusy).not.toHaveAttribute("aria-disabled", "true");
  await disabledWhenBusy.click();
  await expect.element(disabledWhenBusy).toHaveAttribute("aria-disabled", "true");
  await expect.element(disabledWhenBusy).toHaveAttribute("aria-busy", "true");
  const restartBox = disabledWhenBusy.element().getBoundingClientRect();
  await userEvent.pointer({
    coords: pagePoint(frame, restartBox.x + 4, restartBox.y + 4),
    keys: "[MouseLeft]",
  });
  await expect.element(stage).toMatchTextContent("Requests: 1");
  await reset.click();
  await site.locator("#tools").getByRole("button", { name: "Dark" }).click();
  await expect.element(add).toHaveStyle({ "background-color": "rgb(241, 241, 241)" });
  await expect
    .element(destructive)
    .toHaveStyle({ "background-color": "rgba(255, 152, 144, 0.24)" });
  await source.fill(themeSample);
  await run.click();
  const accent = stage.getByRole("button", { name: "Accent" });
  await stage.getByText("Apply brand", { exact: true }).click();
  await expect.element(accent).toHaveStyle({ "background-color": "rgb(187, 217, 169)" });
  await site.locator("#tools").getByRole("button", { name: "Light" }).click();
  await expect.element(accent).toHaveStyle({ "background-color": "rgb(53, 85, 56)" });
  await stage.getByText("Restore Neutral", { exact: true }).click();
  await expect.element(accent).toHaveStyle({ "background-color": "rgb(27, 27, 27)" });
});

test("Legacy URLs open the matching localized sample", async () => {
  const { frame, site } = await openSite("index.html?lang=en&page=Checkbox");
  const stage = site.locator("#stage");
  const picker = site.getByRole("combobox", { name: "Example" });
  await expect
    .poll(() => frame.contentWindow.location.href)
    .toBe(new URL("en/checkbox/", siteUrl).href);
  await expect.element(stage.getByRole("checkbox", { name: "Notifications" })).toBeVisible();
  frame.src = new URL("playground/index.html?lang=en&sample=Theme", siteUrl).href;
  await expect
    .poll(() => frame.contentWindow.location.href)
    .toBe(new URL("en/playground/?sample=Theme", siteUrl).href);
  await expect.element(picker).toHaveValue("Theme");
  await expect.element(stage.getByRole("button", { name: "Accent" })).toBeVisible();
});

test("An asynchronous Button can transfer focus to an input", async () => {
  const { site } = await openSite("en/playground/?sample=Theme");
  const stage = site.locator("#stage");
  const source = site.locator("#source");
  const run = site.locator("#run");
  await expect.element(stage.getByRole("button", { name: "Accent" })).toBeVisible();
  for (const [role, label] of [
    ["link", "测试：带 href"],
    ["button", "对照：不带 href"],
  ]) {
    await source.fill(focusSample);
    await run.click();
    const trigger = stage.getByRole(role, { name: label, exact: true });
    const target = stage.getByRole("textbox", { name: "目标输入框" });
    await expect.element(trigger).toBeVisible();
    (await target.findElement()).focus();
    await userEvent.tab({ shift: true });
    if (role === "link") {
      await userEvent.tab({ shift: true });
    }
    await expect.element(trigger).toHaveFocus();
    await userEvent.keyboard("{Enter}");
    await expect.element(trigger).toHaveAttribute("aria-busy", "true");
    await expect.element(target).toHaveFocus();
    await userEvent.keyboard("abc");
    await expect.element(target).toHaveValue("abc");
    await expect.element(trigger, { timeout: 7000 }).not.toHaveAttribute("aria-busy", "true");
    await expect.element(target).toHaveFocus();
  }
});

test("The narrow documentation page is readable without JavaScript", async () => {
  const { frame, site } = await openSite("en/dialog/index.html", {
    width: 320,
    height: 740,
    scripts: false,
  });
  await expect.element(site.getByRole("heading", { name: "Dialog", exact: true })).toBeVisible();
  await expect.element(site.locator("#article")).toMatchTextContent("DialogProps");
  await expect.element(site.locator("header")).toHaveStyle({ display: "flex" });
  expect(frame.contentDocument.documentElement.scrollWidth).toBe(320);
});

test("Text clamping preserves the accessible label and keyboard focus", async () => {
  const { frame, site } = await openSite("en/text/");
  const stage = site.locator("#stage");
  const text = stage.locator('[data-testid="summary"]');
  const expand = stage.getByRole("button", { name: "Show all lines" });
  const bold = stage.getByRole("button", { name: "Toggle bold total" });
  await expect.element(expand, { timeout: 30000 }).toBeVisible();
  const snapshot = await commands.ariaSnapshot(stage);
  expect(snapshot).toContain(
    "The agent reviewed the workspace, updated three files, and ran the checks. 它已完成检查。",
  );
  expect(snapshot).not.toContain("…");
  expect(text.element().innerText).toContain("…");
  const clampedHeight = text.element().getBoundingClientRect().height;
  const heading = stage.getByText("Workspace activity", { exact: true }).element();
  const supporting = stage.getByText("Session summary", { exact: true }).element();
  const headingSize = parseFloat(getComputedStyle(heading).fontSize);
  const supportingSize = parseFloat(getComputedStyle(supporting).fontSize);
  expect(headingSize).toBeGreaterThan(supportingSize);
  await expect.element(site.locator("#article")).toMatchTextContent("TextProps");
  (await expand.findElement()).focus();
  await userEvent.tab();
  await expect.element(bold).toHaveFocus();
  await userEvent.tab({ shift: true });
  await expect.element(expand).toHaveFocus();
  await userEvent.keyboard("{Enter}");
  const collapse = stage.getByRole("button", { name: "Show fewer lines" });
  await expect.element(collapse).toHaveFocus();
  expect(text.element().getBoundingClientRect().height).toBeGreaterThan(clampedHeight);
  await userEvent.keyboard("{Enter}");
  await expect.element(expand).toHaveFocus();
  expect(text.element().getBoundingClientRect().height).toBe(clampedHeight);
  await site.getByRole("link", { name: "中文", exact: true }).click();
  await expect.poll(() => frame.contentWindow.location.href).toBe(new URL("text/", siteUrl).href);
  await expect.element(site.locator("#description")).toMatchTextContent("辅助技术仍可读取完整文字");
  await site.getByRole("link", { name: "在 Playground 中打开" }).click();
  await expect.element(site.getByRole("combobox", { name: "示例" })).toHaveValue("Text");
  await expect.element(expand, { timeout: 30000 }).toBeVisible();
});
