import { expect, test } from "vitest";
import { userEvent } from "vitest/browser";
import { openSite, siteUrl } from "./browser.js";

test("Verify ScrollableArea in the built documentation's Chromium playground", async () => {
  const { frame, site } = await openSite("scrollable-area/");
  await expect.element(site.locator("#article")).toMatchTextContent("Rust 用法");
  await expect.element(site.locator("#article")).toMatchTextContent("ScrollableAreaProps");
  await expect.element(site.locator("#article")).toMatchTextContent("scrollable_area(");
  await site.getByRole("link", { name: "English", exact: true }).click();
  await expect
    .poll(() => frame.contentWindow.location.href)
    .toBe(new URL("en/scrollable-area/", siteUrl).href);
  await expect.element(site.locator("#article")).toMatchTextContent("Rust example");
  const stage = site.locator("#stage");
  const history = stage.getByRole("checkbox", { name: "Show activity history" });
  const activity = stage.getByRole("region", { name: "Workspace activity" });
  const files = stage.getByRole("group", { name: "Open files" });
  await expect.element(activity, { timeout: 30000 }).toHaveAttribute("tabindex", "0");
  await expect.element(files).toHaveAttribute("tabindex", "0");
  (await history.findElement()).focus();
  await userEvent.tab();
  await expect.element(activity).toHaveFocus();
  await expect.element(activity).toHaveStyle({ "outline-width": "2px" });
  await userEvent.keyboard("{End}");
  await expect
    .poll(() => {
      const { scrollTop, clientHeight, scrollHeight } = activity.element();
      return scrollTop > 0 && scrollTop + clientHeight >= scrollHeight - 1;
    })
    .toBe(true);
  await activity.wheel({ delta: { y: -80 } });
  await expect.poll(() => activity.element().scrollTop).toBe(0);
  await userEvent.tab();
  await expect.element(files).toHaveFocus();
  await userEvent.keyboard("{ArrowRight}");
  await expect.poll(() => files.element().scrollLeft).toBeGreaterThan(0);
  const source = site.locator("#source");
  const original = source.element().value;
  const before = '<CheckboxInput label="Show activity history"';
  const after = `<View onMouseEnter={() => showHistory.set(false)}><Text>Clear history</Text></View>
      <CheckboxInput label="Show activity history"`;
  expect(original.includes(before)).toBeTruthy();
  await source.fill(original.replace(before, after));
  await site.locator("#run").click();
  const clear = stage.getByText("Clear history", { exact: true });
  await expect.element(clear).toBeVisible();
  (await history.findElement()).focus();
  await userEvent.tab();
  await expect.element(activity).toHaveFocus();
  await clear.hover();
  await expect
    .element(stage.getByText("Changes reviewed", { exact: true }))
    .not.toBeInTheDocument();
  await expect.element(activity).toHaveFocus();
  await userEvent.tab();
  await expect.element(files).toHaveFocus();
  await expect.element(activity).not.toHaveAttribute("tabindex", "0");
  await userEvent.tab({ shift: true });
  await expect.element(history).toHaveFocus();
  await userEvent.keyboard(" ");
  await expect.element(activity).toHaveAttribute("tabindex", "0");
  await userEvent.tab();
  await expect.element(activity).toHaveFocus();
  await source.fill(`import { mount, Text } from "nsh";
import { ScrollableArea } from "astryx-nsh";
mount(() => <ScrollableArea label="Outer padding" width={240} height={100} padding={4}>
  <ScrollableArea label="Bleeding viewport" height={80} isFullBleed padding={2}
    paddingInline={3} paddingInlineStart={1}>
    <Text>Padding marker</Text>
  </ScrollableArea>
</ScrollableArea>);`);
  await site.locator("#run").click();
  const outer = stage.getByRole("group", { name: "Outer padding" });
  const inner = stage.getByRole("group", { name: "Bleeding viewport" });
  const marker = stage.getByText("Padding marker", { exact: true });
  await expect.element(marker).toBeVisible();
  const [outerBox, innerBox, markerBox] = [
    outer.element().getBoundingClientRect(),
    inner.element().getBoundingClientRect(),
    marker.element().getBoundingClientRect(),
  ];
  expect(outerBox && innerBox && markerBox).toBeTruthy();
  expect(Math.abs(innerBox.x - outerBox.x)).toBeLessThanOrEqual(1);
  expect(Math.abs(innerBox.width - outerBox.width)).toBeLessThanOrEqual(1);
  expect(Math.abs(innerBox.y - outerBox.y)).toBeLessThanOrEqual(1);
  expect(Math.abs(markerBox.x - innerBox.x - 4)).toBeLessThanOrEqual(1);
  expect(Math.abs(markerBox.y - innerBox.y - 8)).toBeLessThanOrEqual(1);
  await source.fill(original);
  await site.locator("#run").click();
  await site.getByRole("link", { name: "Open in Playground" }).click();
  await expect
    .element(site.getByRole("combobox", { name: "Example" }))
    .toHaveValue("ScrollableArea");
  await expect.element(activity).toBeVisible();
});
