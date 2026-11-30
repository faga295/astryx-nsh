import { expect, test } from "vitest";
import { page, userEvent } from "vitest/browser";
import { openSite, siteUrl } from "./browser.js";

const details = "Running tasks will pause and resume after maintenance.";
test("Exercise the Banner in the built documentation runtime with Chromium", async () => {
  const { frame, site } = await openSite("en/banner/", { width: 1280, height: 1024 });
  const article = site.locator("#article");
  const stage = site.locator("#stage");
  const notice = stage.getByText("Scheduled maintenance", { exact: true });
  await expect.element(notice, { timeout: 30000 }).toBeVisible();
  await expect.element(article).toMatchTextContent("BannerProps");
  await expect
    .element(article)
    .toMatchTextContent('banner("Scheduled maintenance", BannerStatus::Info)');
  await expect.element(stage.getByText("Storage is almost full", { exact: true })).toBeVisible();
  await expect
    .element(stage.getByText("Check your network connection, then reconnect."))
    .toBeVisible();
  await expect.element(stage.getByText("Preferences saved", { exact: true })).toBeVisible();
  await expect.element(stage.getByRole("alert")).not.toBeInTheDocument();
  expect(
    stage
      .locator("[aria-live]")
      .elements()
      .every((element) => !element.textContent.trim()),
  ).toBeTruthy();
  // The example supplies its own Text node for the warning. Exercise the
  // built-in title colors for all four statuses using a plain warning title.
  const source = site.locator("#source");
  const sample = source.element().value;
  const plainTitle = sample.replace(
    "title={<Text>Storage is almost full</Text>}",
    'title="Storage is almost full"',
  );
  expect(plainTitle).not.toBe(sample);
  await source.fill(plainTitle);
  await site.locator("#run").click();
  const colors = [
    ["Scheduled maintenance", "rgb(0, 57, 120)", "rgb(161, 202, 255)"],
    ["Storage is almost full", "rgb(75, 57, 0)", "rgb(238, 196, 72)"],
    ["Workspace connection failed", "rgb(118, 0, 12)", "rgb(255, 174, 167)"],
    ["Preferences saved", "rgb(0, 73, 11)", "rgb(144, 202, 144)"],
  ];
  for (const [title, light] of colors) {
    await expect.element(stage.getByText(title, { exact: true })).toHaveStyle({ color: light });
  }
  const tools = site.locator("#tools");
  await tools.getByRole("button", { name: "Dark" }).click();
  for (const [title, , dark] of colors) {
    await expect.element(stage.getByText(title, { exact: true })).toHaveStyle({ color: dark });
  }
  await tools.getByRole("button", { name: "Light" }).click();
  const opener = stage.getByRole("button", { name: "Hide maintenance notice" });
  const action = stage.getByRole("button", { name: "Review schedule" });
  const show = stage.getByRole("button", { name: "Show details for Scheduled maintenance" });
  const hide = stage.getByRole("button", { name: "Hide details for Scheduled maintenance" });
  const dismiss = stage.getByRole("button", { name: "Dismiss Scheduled maintenance" });
  (await opener.findElement()).focus();
  await userEvent.tab();
  await expect.element(action).toHaveFocus();
  await userEvent.keyboard("{Enter}");
  await expect.element(stage.getByText("Schedule reviewed", { exact: true })).toBeVisible();
  await userEvent.tab();
  await expect.element(show).toHaveFocus();
  await expect.element(show).toHaveAttribute("aria-expanded", "false");
  await expect.element(stage.getByText(details)).not.toBeInTheDocument();
  await userEvent.keyboard(" ");
  await expect.element(hide).toHaveFocus();
  await expect.element(hide).toHaveAttribute("aria-expanded", "true");
  await expect.element(stage.getByText(details)).toBeVisible();
  const controlledId = hide.element().getAttribute("aria-controls");
  expect(controlledId, "Open disclosure must refer to its details").toBeTruthy();
  await expect.element(stage.locator(`[id="${controlledId}"]`)).toMatchTextContent(details);
  await userEvent.keyboard("{Enter}");
  await expect.element(show).toHaveFocus();
  await expect.element(stage.getByText(details)).not.toBeInTheDocument();
  await userEvent.tab();
  await expect.element(dismiss).toHaveFocus();
  await userEvent.keyboard(" ");
  await expect.element(notice).not.toBeInTheDocument();
  await expect
    .element(stage.getByRole("button", { name: "Show maintenance notice" }))
    .toHaveFocus();
  await userEvent.keyboard("{Enter}");
  await expect.element(notice).toBeVisible();
  await site.locator("#language").click();
  await expect.poll(() => frame.contentWindow.location.href).toBe(new URL("banner/", siteUrl).href);
  await expect.element(article).toMatchTextContent("详情默认收起");
  await expect.element(notice).toBeVisible();
  await article.getByRole("link", { name: "在 Playground 中打开" }).click();
  await expect
    .poll(() => frame.contentWindow.location.href)
    .toBe(new URL("playground/?sample=Banner", siteUrl).href);
  await expect.element(site.getByRole("combobox", { name: "示例" })).toHaveValue("Banner");
  await expect.element(notice).toBeVisible();
  await site.locator("#source").fill(`import { mount, signal, Text, View } from "nsh";
import { Banner, Button } from "astryx-nsh";

function App() {
  const open = signal(false);
  const requested = signal(false);
  return <View class="p-2 gap-2">
    <Banner
      status="error" title={<Text>Connection lost</Text>} description={<Text>Reconnect immediately.</Text>}
      urgent collapsible={{isOpen: open(), onOpenChange: (next) => requested.set(next)}}
      endContent={<Button label="Apply request" onClick={() => open.set(requested())} />}
    >
      <Text>Check the workspace connection.</Text>
      <Button label="Close details" onClick={() => open.set(false)} />
    </Banner>
    <Banner status="warning" title="Storage warning" collapsible={{defaultIsOpen: true}}>
      <Text>Free disk space.</Text>
    </Banner>
  </View>;
}

mount(App);
`);
  await site.locator("#run").click();
  const alert = stage.getByRole("alert");
  await expect.element(alert).toMatchTextContent("Connection lost");
  await expect.element(alert).toMatchTextContent("Reconnect immediately.");
  await expect.element(alert.getByRole("button")).not.toBeInTheDocument();
  await expect.element(alert).not.toMatchTextContent("Check the workspace connection.");
  await expect.element(stage.getByText("Free disk space.")).toBeVisible();
  const controlledShow = stage.getByRole("button", { name: "Show details for Connection lost" });
  await controlledShow.click();
  await expect.element(controlledShow).toHaveAttribute("aria-expanded", "false");
  await expect.element(stage.getByText("Check the workspace connection.")).not.toBeInTheDocument();
  const apply = stage.getByRole("button", { name: "Apply request" });
  await apply.click();
  const controlledHide = stage.getByRole("button", { name: "Hide details for Connection lost" });
  await expect.element(controlledHide).toHaveAttribute("aria-expanded", "true");
  await expect.element(stage.getByText("Check the workspace connection.")).toBeVisible();
  (await apply.findElement()).focus();
  await userEvent.tab();
  await expect.element(controlledHide).toHaveFocus();
  await userEvent.tab();
  await expect.element(stage.getByRole("button", { name: "Close details" })).toHaveFocus();
  await userEvent.keyboard("{Enter}");
  await expect.element(controlledShow).toHaveFocus();
  await expect
    .element(stage.getByRole("button", { name: "Close details" }))
    .not.toBeInTheDocument();
  await expect.element(site.locator("#error")).not.toBeVisible();
  await page.viewport(390, 850);
  await expect.element(stage.getByRole("button", { name: "Apply request" })).toBeVisible();
  const preview = stage.element();
  expect(preview.scrollWidth, "Narrow preview overflows").toBeLessThanOrEqual(preview.clientWidth);
});
