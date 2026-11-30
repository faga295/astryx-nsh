import { expect, test } from "vitest";
import { page, userEvent } from "vitest/browser";
import { openSite, siteUrl } from "./browser.js";

test("Exercise Markdown in the served bilingual documentation site", async () => {
  const { frame, site } = await openSite("en/markdown/", { width: 1280, height: 720 });
  const stage = site.locator("#stage");
  const source = site.locator("#source");
  const link = stage.getByRole("link", { name: "setup guide" });
  const copy = stage.getByRole("button", { name: "Copy code" });
  await expect
    .element(stage.getByRole("heading", { name: "Workspace notes", level: 1 }), { timeout: 30000 })
    .toBeVisible();
  await expect.element(site.locator("#article")).toMatchTextContent("interface MarkdownProps");
  (await source.findElement()).focus();
  await userEvent.tab();
  await expect.element(link).toHaveFocus();
  await userEvent.keyboard("{Enter}");
  await expect.element(stage).toMatchTextContent("Selected link: https://example.com/setup");
  await expect
    .poll(() => frame.contentWindow.location.href)
    .toBe(new URL("en/markdown/", siteUrl).href);
  await userEvent.tab();
  await expect.element(copy).toHaveFocus();
  await userEvent.keyboard("{Enter}");
  await expect
    .poll(() => frame.contentWindow.navigator.clipboard.readText())
    .toBe("nsh check examples");
  await userEvent.tab({ shift: true });
  await expect.element(link).toHaveFocus();
  await stage.getByRole("button", { name: "Preview streaming" }).click();
  await expect.element(stage).toMatchTextContent("Receiving results");
  await stage.getByRole("button", { name: "Reset notes" }).click();
  await expect.element(stage).not.toMatchTextContent("Receiving results");
  await site.getByRole("link", { name: "中文", exact: true }).click();
  await expect
    .poll(() => frame.contentWindow.location.href)
    .toBe(new URL("markdown/", siteUrl).href);
  await expect.element(site.locator("#article")).toMatchTextContent("围栏代码");
  await site.getByRole("link", { name: "在 Playground 中打开" }).click();
  await expect.element(site.getByRole("combobox", { name: "示例" })).toHaveValue("Markdown");
  await expect
    .element(stage.getByRole("heading", { name: "Workspace notes", level: 1 }))
    .toBeVisible();
  const playgroundUrl = frame.contentWindow.location.href;
  const badge = new URL("/tests/fixtures/markdown-badge.svg", location.origin).href;
  const content = `## Review

- [x] Review complete

| File | Result | Reviewer | Time |
| --- | --- | --- | --- |
| notes.md | Ready | Lee | 10:00 |

See https://example.com/review for the review log.

[Local file](file:///notes.md) ![Image description](data:image/png,empty)

[![Build status](${badge})](https://example.com/build)

[Read **![Guide badge](${badge}) the guide**](https://example.com/guide)
`;
  await source.fill(`import { mount, Scroll, signal, Text } from "nsh";
import { Markdown } from "astryx-nsh";
const selectedLink = signal("");
mount(() => <Scroll class="flex-1"><Markdown source={${JSON.stringify(content)}} headingLevelStart={3} autolink="gfm" onLinkPress={({ href }) => selectedLink.set(href)} /><Text>{selectedLink()}</Text></Scroll>);`);
  await site.locator("#run").click();
  await expect.element(stage.getByRole("heading", { name: "Review", level: 4 })).toBeVisible();
  await expect.element(stage.getByRole("checkbox", { name: "Review complete" })).toBeChecked();
  const table = stage.getByRole("table");
  await expect.element(table.getByRole("columnheader", { name: "File" })).toBeVisible();
  await expect.element(table.getByRole("cell", { name: "notes.md" })).toBeVisible();
  await expect.element(stage).toMatchTextContent("Image description");
  await expect.element(stage.getByRole("link", { name: "Local file" })).not.toBeInTheDocument();
  await expect
    .element(stage.getByRole("link", { name: "https://example.com/review" }))
    .toBeVisible();
  const build = stage.getByRole("link", { name: "Build status" });
  const buildImage = build.getByRole("img", { name: "Build status" }).locator("img");
  await expect.element(buildImage).toBeVisible();
  await expect.poll(() => buildImage.element().naturalWidth).toBe(48);
  await expect.element(buildImage).toHaveStyle({ width: "48px" });
  await build.click();
  await expect.element(stage.getByText("https://example.com/build", { exact: true })).toBeVisible();
  await expect.poll(() => frame.contentWindow.location.href).toBe(playgroundUrl);
  const guide = stage.getByRole("link", { name: "Read Guide badge the guide" });
  await expect
    .element(guide.getByRole("img", { name: "Guide badge" }).locator("img"))
    .toBeVisible();
  await expect.element(guide).toMatchTextContent("the guide");
  (await guide.findElement()).focus();
  await userEvent.keyboard("{Enter}");
  await expect.element(stage.getByText("https://example.com/guide", { exact: true })).toBeVisible();
  const viewport = stage.getByRole("region", { name: "File, Result, Reviewer, Time" });
  expect(viewport.element().tabIndex).toBe(-1);
  await page.viewport(320, 800);
  await expect.element(viewport).toHaveAttribute("tabindex", "0");
  (await viewport.findElement()).focus();
  await userEvent.keyboard("{ArrowRight}");
  await expect
    .poll(() =>
      stage
        .locator('[role="region"]')
        .elements()
        .some((region) => region.scrollLeft > 0),
    )
    .toBe(true);
});
