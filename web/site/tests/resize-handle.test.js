import { expect, test } from "vitest";
import { userEvent } from "vitest/browser";
import { openSite, pagePoint, siteUrl } from "./browser.js";

test("Verify resize handle in the built Chromium playground", async () => {
  const { frame, site } = await openSite("en/resize-handle/");
  const stage = site.locator("#stage");
  const source = site.locator("#source");
  const run = site.locator("#run");
  const reset = site.locator("#reset");
  const sidebar = stage.getByRole("slider", { name: "Sidebar width" });
  const consoleSlider = stage.getByRole("slider", { name: "Console height" });
  await expect.element(sidebar, { timeout: 30000 }).toHaveAttribute("aria-valuenow", "120");
  await expect.element(sidebar).toHaveAttribute("aria-valuemin", "80");
  await expect.element(sidebar).toHaveAttribute("aria-valuemax", "180");
  await expect.element(sidebar).toHaveAttribute("aria-orientation", "horizontal");
  await expect.element(consoleSlider).toHaveAttribute("aria-orientation", "vertical");
  (await source.findElement()).focus();
  await userEvent.tab();
  await expect.element(sidebar).toHaveFocus();
  await expect.element(sidebar).toHaveStyle({ "outline-width": "2px" });
  await userEvent.keyboard("{ArrowDown}");
  await expect.element(sidebar).toHaveAttribute("aria-valuenow", "120");
  await userEvent.keyboard("{ArrowRight}");
  await expect.element(sidebar).toHaveAttribute("aria-valuenow", "130");
  await expect.element(stage).toMatchTextContent("Sidebar: 130");
  await userEvent.keyboard("{Shift>}{ArrowRight}{/Shift}");
  await expect.element(sidebar).toHaveAttribute("aria-valuenow", "180");
  await userEvent.keyboard("{Home}");
  await expect.element(sidebar).toHaveAttribute("aria-valuenow", "80");
  await userEvent.tab();
  await expect.element(consoleSlider).toHaveFocus();
  await userEvent.keyboard("{ArrowUp}");
  await expect.element(consoleSlider).toHaveAttribute("aria-valuenow", "74");
  await userEvent.keyboard("{End}");
  await expect.element(consoleSlider).toHaveAttribute("aria-valuenow", "96");
  let grip = sidebar.element().getBoundingClientRect();
  let x = grip.x + grip.width / 2;
  let y = grip.y + grip.height / 2;
  await userEvent.pointer([
    { coords: pagePoint(frame, x, y), keys: "[MouseLeft>]" },
    { coords: pagePoint(frame, x + 45, y + 14) },
  ]);
  await expect.element(sidebar).toHaveAttribute("aria-valuenow", "125");
  await userEvent.pointer({ coords: pagePoint(frame, x + 160, y) });
  await expect.element(sidebar).toHaveAttribute("aria-valuenow", "180");
  await userEvent.pointer({ coords: pagePoint(frame, x + 25, y), keys: "[/MouseLeft]" });
  await expect.element(sidebar).toHaveAttribute("aria-valuenow", "105");
  await expect.element(stage).toMatchTextContent("Sidebar: 105");
  const example = source.element().value;
  const disabledExample = example.replaceAll(
    'label="Sidebar width"',
    'label="Sidebar width" isDisabled',
  );
  expect(disabledExample).not.toBe(example);
  await source.fill(disabledExample);
  await run.click();
  await expect.element(sidebar).toHaveAttribute("aria-disabled", "true");
  (await source.findElement()).focus();
  await userEvent.tab();
  await expect.element(consoleSlider).toHaveFocus();
  grip = sidebar.element().getBoundingClientRect();
  x = grip.x + grip.width / 2;
  y = grip.y + grip.height / 2;
  await userEvent.pointer([
    { coords: pagePoint(frame, x, y), keys: "[MouseLeft>]" },
    { coords: pagePoint(frame, x + 45, y), keys: "[/MouseLeft]" },
  ]);
  await expect.element(sidebar).toHaveAttribute("aria-valuenow", "120");
  await reset.click();
  await expect.element(sidebar).not.toHaveAttribute("aria-disabled", "true");
  await site.getByRole("link", { name: "中文", exact: true }).click();
  await expect
    .poll(() => frame.contentWindow.location.href)
    .toBe(new URL("resize-handle/", siteUrl).href);
  await expect.element(site.locator("#article")).toMatchTextContent("用 Tab 移到手柄");
  await expect.element(site.locator("#article")).toMatchTextContent("ResizeHandleProps");
  await expect.element(sidebar).toBeVisible();
});
