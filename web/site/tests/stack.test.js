import { expect, test } from "vitest";
import { userEvent } from "vitest/browser";
import { openSite } from "./browser.js";

test("Verify keyboard scrolling in the built Stack playground", async () => {
  const { site } = await openSite("en/playground/?sample=Stack");
  const stage = site.locator("#stage");
  const toggle = stage.getByRole("button", { name: "Toggle scrolling", exact: true });
  await expect.element(toggle, { timeout: 30000 }).toBeVisible();
  const viewports = [
    ["Vertical viewport", "Stack viewport end", "End", "scrollTop"],
    ["Item viewport", "Item viewport end", "End", "scrollTop"],
    ["Horizontal viewport", "Horizontal end", "ArrowRight", "scrollLeft"],
  ];
  (await toggle.findElement()).focus();
  await userEvent.keyboard("{Enter}");
  for (const [name] of viewports) {
    await expect.element(stage.getByRole("group", { name, exact: true })).not.toBeInTheDocument();
  }
  await userEvent.keyboard("{Enter}");
  const fitting = stage.getByRole("group", { name: "Fitting viewport", exact: true });
  await expect.element(fitting).not.toHaveAttribute("tabindex", "0");
  for (const [name, child, key, offset] of viewports) {
    const viewport = stage.getByRole("group", { name, exact: true });
    await userEvent.tab();
    await expect.element(viewport).toHaveFocus();
    expect(viewport.element()[offset]).toBe(0);
    await userEvent.keyboard(`{${key}}`);
    await expect.poll(() => viewport.element()[offset]).toBeGreaterThan(0);
    await expect.element(viewport).toHaveFocus();
    await userEvent.tab();
    await expect.element(stage.getByRole("button", { name: child, exact: true })).toHaveFocus();
  }
});
