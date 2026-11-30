import { expect, test } from "vitest";
import { userEvent } from "vitest/browser";
import { openSite, siteUrl } from "./browser.js";

test("Verify popover in the built Chromium playground", async () => {
  const { frame, site } = await openSite("en/popover/");
  const stage = site.locator("#stage");
  const filters = stage.getByRole("button", { name: "Filters", exact: true });
  const panel = stage.getByRole("dialog", { name: "Project filters" });
  const archived = panel.getByRole("checkbox", { name: "Include archived" });
  const refresh = stage.getByRole("button", { name: "Refresh" });
  await expect.element(filters, { timeout: 30000 }).toHaveAttribute("aria-expanded", "false");
  (await filters.findElement()).focus();
  await userEvent.keyboard("{Enter}");
  await expect.element(panel).toHaveFocus();
  await expect.element(filters).toHaveAttribute("aria-expanded", "true");
  expect(filters.element().getAttribute("aria-controls")).toBe(panel.element().getAttribute("id"));
  expect(panel.element().getAttribute("id")).toBeTruthy();
  let triggerBounds = filters.element().getBoundingClientRect();
  let panelBounds = panel.element().getBoundingClientRect();
  expect(Math.abs(panelBounds.x - triggerBounds.x)).toBeLessThan(2);
  expect(Math.abs(panelBounds.y - triggerBounds.y - triggerBounds.height - 6)).toBeLessThan(2);
  await userEvent.tab();
  await expect.element(archived).toHaveFocus();
  await userEvent.keyboard(" ");
  await expect.element(archived).toBeChecked();
  await userEvent.keyboard("{Escape}");
  await expect.element(panel).not.toBeInTheDocument();
  await expect.element(filters).toHaveFocus();
  await userEvent.keyboard(" ");
  await panel.getByRole("button", { name: "Done" }).click();
  await expect.element(panel).not.toBeInTheDocument();
  await expect.element(filters).toHaveFocus();
  await expect.element(stage).toMatchTextContent("Showing all projects");
  await userEvent.keyboard("{Enter}");
  await expect.element(panel).toHaveFocus();
  await refresh.click();
  await expect.element(panel).not.toBeInTheDocument();
  await expect.element(filters).toHaveFocus();
  await userEvent.keyboard("{Enter}");
  await expect.element(panel).toHaveFocus();
  (await refresh.findElement()).focus();
  await refresh.click();
  await expect.element(panel).not.toBeInTheDocument();
  await expect.element(refresh).toHaveFocus();
  await expect.element(stage).toMatchTextContent("Refreshes: 2");
  await expect.element(filters).toHaveAttribute("aria-expanded", "false");
  const details = stage.getByRole("button", { name: "Details" });
  const detailsPanel = stage.getByRole("dialog", { name: "View details" });
  triggerBounds = details.element().getBoundingClientRect();
  await details.click();
  await expect.element(detailsPanel).toBeVisible();
  panelBounds = detailsPanel.element().getBoundingClientRect();
  expect(Math.abs(panelBounds.y + panelBounds.height + 6 - triggerBounds.y)).toBeLessThan(2);
  expect(
    Math.abs(panelBounds.x + panelBounds.width - triggerBounds.x - triggerBounds.width),
  ).toBeLessThan(2);
  await userEvent.keyboard("{Escape}");
  await expect.element(detailsPanel).not.toBeInTheDocument();
  await site.getByRole("link", { name: "中文", exact: true }).click();
  await expect
    .poll(() => frame.contentWindow.location.href)
    .toBe(new URL("popover/", siteUrl).href);
  await expect
    .element(site.locator("#article"))
    .toMatchTextContent("Filters 通过 isOpen 和 onOpenChange");
  await expect.element(site.locator("#article")).toMatchTextContent("PopoverProps");
});
