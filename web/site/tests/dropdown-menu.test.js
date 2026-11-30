import { expect, test } from "vitest";
import { userEvent } from "vitest/browser";
import { openSite, pagePoint, siteUrl } from "./browser.js";

test("Exercise the published Dropdown Menu example in Chromium", async () => {
  const { frame, site } = await openSite("en/dropdown-menu/");
  const stage = site.locator("#stage");
  const trigger = stage.getByRole("button", { name: "Project actions" });
  const back = stage.getByRole("button", { name: "Back" });
  const refresh = stage.getByRole("button", { name: "Refresh" });
  const menu = stage.getByRole("menu");
  const rename = stage.getByRole("menuitem", { name: "Rename" });
  const duplicate = stage.getByRole("menuitem", { name: "Duplicate" });
  const share = stage.getByRole("menuitem", { name: "Share" });
  const archive = stage.getByRole("menuitem", { name: "Archive", exact: true });
  await expect.element(trigger, { timeout: 30000 }).toHaveAttribute("aria-expanded", "false");
  await expect.element(trigger).toHaveAttribute("aria-haspopup", "true");
  (await trigger.findElement()).focus();
  await userEvent.keyboard("{ArrowUp}");
  await expect.element(trigger).toHaveAttribute("aria-expanded", "true");
  await expect.element(archive).toHaveFocus();
  await expect.element(duplicate).toHaveAttribute("aria-disabled", "true");
  const anchorBounds = trigger.element().getBoundingClientRect();
  let menuBounds = menu.element().closest('[role="group"]').getBoundingClientRect();
  expect(Math.abs(menuBounds.x - anchorBounds.x)).toBeLessThan(2);
  expect(Math.abs(menuBounds.y - anchorBounds.y - anchorBounds.height - 6)).toBeLessThan(2);
  await userEvent.keyboard("{Home}");
  await expect.element(rename).toHaveFocus();
  await userEvent.keyboard("{ArrowDown}");
  await expect.element(share).toHaveFocus();
  await userEvent.keyboard("{End}");
  await expect.element(archive).toHaveFocus();
  await userEvent.keyboard("{ArrowDown}");
  await expect.element(rename).toHaveFocus();
  await userEvent.keyboard("a");
  await expect.element(archive).toHaveFocus();
  await userEvent.keyboard("{ArrowUp}");
  const checkbox = stage.getByRole("menuitemcheckbox", { name: "Show archived" });
  await expect.element(checkbox).toHaveFocus();
  await expect.element(checkbox).toHaveAttribute("aria-checked", "false");
  await userEvent.keyboard(" ");
  await expect.element(checkbox).toHaveAttribute("aria-checked", "true");
  await expect.element(stage).toMatchTextContent("Showing all projects");
  await expect.element(stage).toMatchTextContent("Actions: 0");
  await userEvent.keyboard("{Escape}");
  await expect.element(menu).not.toBeInTheDocument();
  await expect.element(trigger).toHaveFocus();
  await userEvent.keyboard("{Enter}");
  await expect.element(rename).toHaveFocus();
  await userEvent.keyboard("{ArrowDown}");
  await expect.element(share).toHaveFocus();
  await userEvent.keyboard("{ArrowRight}");
  const copyLink = stage.getByRole("menuitem", { name: "Copy link" });
  await expect.element(copyLink).toHaveFocus();
  await userEvent.keyboard("{Enter}");
  await expect.element(menu).not.toBeInTheDocument();
  await expect.element(trigger).toHaveFocus();
  await expect.element(stage).toMatchTextContent("Copy link");
  await expect.element(stage).toMatchTextContent("Actions: 1");
  await userEvent.keyboard(" ");
  await expect.element(rename).toHaveFocus();
  await userEvent.tab();
  await expect.element(menu).not.toBeInTheDocument();
  await expect.element(refresh).toHaveFocus();
  (await trigger.findElement()).focus();
  await userEvent.keyboard("{ArrowDown}");
  await expect.element(rename).toHaveFocus();
  await userEvent.tab({ shift: true });
  await expect.element(menu).not.toBeInTheDocument();
  await expect.element(back).toHaveFocus();
  await trigger.click();
  await expect.element(menu).toBeVisible();
  const disabledBounds = duplicate.element().getBoundingClientRect();
  await userEvent.pointer({
    coords: pagePoint(frame, disabledBounds.x + 4, disabledBounds.y + 4),
    keys: "[MouseLeft]",
  });
  await expect.element(menu).toBeVisible();
  await expect.element(stage).toMatchTextContent("Actions: 1");
  await refresh.click();
  await expect.element(menu).not.toBeInTheDocument();
  await expect.element(stage).toMatchTextContent("Refresh");
  await expect.element(stage).toMatchTextContent("Actions: 2");
  const more = stage.getByRole("button", { name: "More actions" });
  await more.click();
  menuBounds = menu.element().closest('[role="group"]').getBoundingClientRect();
  const moreBounds = more.element().getBoundingClientRect();
  expect(Math.abs(menuBounds.y + menuBounds.height + 6 - moreBounds.y)).toBeLessThan(2);
  expect(Math.abs(menuBounds.x + menuBounds.width - moreBounds.x - moreBounds.width)).toBeLessThan(
    2,
  );
  await more.click();
  await expect.element(menu).not.toBeInTheDocument();
  await site.getByRole("link", { name: "中文", exact: true }).click();
  await expect
    .poll(() => frame.contentWindow.location.href)
    .toBe(new URL("dropdown-menu/", siteUrl).href);
  await expect.element(site.locator("#description")).toMatchTextContent("从按钮打开操作菜单");
  const article = site.locator("#article");
  for (const props of ["DropdownMenuProps", "DropdownMenuItemProps", "DropdownMenuSubMenuProps"]) {
    await expect.element(article).toMatchTextContent(props);
  }
  const declarations = await fetch(new URL("samples/api.d.ts", siteUrl).href);
  expect(
    declarations.ok &&
      (await declarations.text()).includes("export interface DropdownMenuItemProps"),
  ).toBeTruthy();
});
