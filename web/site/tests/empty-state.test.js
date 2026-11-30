import { expect, test } from "vitest";
import { userEvent } from "vitest/browser";
import { openSite, siteUrl } from "./browser.js";

test("Verify empty state in the built Chromium playground", async () => {
  const { frame, site } = await openSite("en/empty-state/");
  const stage = site.locator("#stage");
  const source = site.locator("#source");
  const run = site.locator("#run");
  const title = stage.getByRole("heading", { name: "No matching projects", level: 2 });
  await expect.element(title, { timeout: 30000 }).toBeVisible();
  await expect
    .element(stage.getByRole("img", { name: "Search illustration" }))
    .not.toBeInTheDocument();
  await expect.element(stage.getByText("⌕", { exact: true })).toBeVisible();
  await expect.element(stage.locator(".nsh-live")).toBeEmptyDOMElement();
  const clear = stage.getByRole("button", { name: /^(Clear filters|清除筛选)$/ });
  const restore = stage.getByRole("button", { name: /^(Restore filters|恢复筛选)$/ });
  expect(
    Math.abs(
      clear.element().getBoundingClientRect().y - restore.element().getBoundingClientRect().y,
    ),
  ).toBeLessThan(1);
  expect(clear.element().getBoundingClientRect().x).toBeLessThan(
    restore.element().getBoundingClientRect().x,
  );
  const standardTitleHeight = title.element().getBoundingClientRect().height;
  (await source.findElement()).focus();
  await userEvent.tab();
  await expect.element(clear).toHaveFocus();
  await userEvent.keyboard(" ");
  const compactTitle = stage.getByRole("heading", { name: "还没有项目", level: 2 });
  await expect.element(compactTitle).toBeVisible();
  expect(compactTitle.element().getBoundingClientRect().height).toBeLessThan(standardTitleHeight);
  await expect
    .element(stage.locator(".nsh-live"))
    .toMatchTextContent(/^还没有项目 创建项目后，它会显示在这里。$/);
  expect(
    clear.element().getBoundingClientRect().y + clear.element().getBoundingClientRect().height,
  ).toBeLessThan(restore.element().getBoundingClientRect().y);
  await expect.element(clear).toHaveFocus();
  await userEvent.tab();
  await expect.element(restore).toHaveFocus();
  await userEvent.keyboard("{Enter}");
  await expect.element(title).toBeVisible();
  await expect.element(restore).toHaveFocus();
  await expect
    .element(stage.locator(".nsh-live"))
    .toMatchTextContent(/^No matching projects Clear the filters to see all projects\.$/);
  await site.getByRole("link", { name: "中文", exact: true }).click();
  await expect
    .poll(() => frame.contentWindow.location.href)
    .toBe(new URL("empty-state/", siteUrl).href);
  await expect.element(site.locator("#description")).toMatchTextContent("紧凑布局");
  await expect.element(site.locator("#article")).toMatchTextContent("EmptyStateProps");
  await site.getByRole("link", { name: "在 Playground 中打开" }).click();
  await expect.element(site.locator("#sample")).toHaveValue("EmptyState");
  await expect.element(title).toBeVisible();
  await source.fill(`import { View, mount, signal } from "nsh";
import { Button, EmptyState } from "astryx-nsh";
mount(() => {
  const show = signal(false);
  return <View>
    <EmptyState title="No files" />
    <Button label="Show results" onClick={() => show.set(true)} />
    {show() && <EmptyState title="No results" announceOnMount />}
  </View>;
});`);
  await run.click();
  await expect.element(stage.getByRole("heading", { name: "No files", level: 3 })).toBeVisible();
  await expect.poll(() => stage.getByRole("button").elements().length).toBe(1);
  await expect.element(stage.locator(".nsh-live")).toBeEmptyDOMElement();
  await stage.getByRole("button", { name: "Show results" }).click();
  await expect.element(stage.getByRole("heading", { name: "No results", level: 3 })).toBeVisible();
  await expect.element(stage.locator(".nsh-live")).toMatchTextContent(/^No results$/);
});
