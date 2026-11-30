import { expect, test } from "vitest";
import { page, userEvent } from "vitest/browser";
import { openSite, siteUrl } from "./browser.js";

test("Exercise ChatToolCalls in the served WASM playground", async () => {
  const { frame, site } = await openSite("en/chat-tool-calls/");
  const stage = site.locator("#stage");
  await expect.element(site.locator("#article")).toMatchTextContent("ChatToolCallsProps");
  await expect.element(site.locator("#article")).toMatchTextContent("chat_tool_calls");
  let composer = stage.getByRole("textbox", { name: "Message" });
  await expect.element(composer, { timeout: 30000 }).toBeVisible();
  await expect.element(stage.getByRole("button", { name: /tool calls/ })).not.toBeInTheDocument();
  await composer.fill("Review README");
  await userEvent.keyboard("{Enter}");
  let group = stage.getByRole("button", { name: /^2 tool calls/ });
  await expect
    .element(stage.getByRole("button", { name: /^2 tool calls.*Load preview.*Pending/ }))
    .toBeInTheDocument();
  await expect
    .element(stage.getByRole("button", { name: /^2 tool calls.*Load preview.*Running/ }))
    .toBeInTheDocument();
  await expect
    .element(
      stage.getByRole("button", {
        name: /^2 tool calls.*Load preview.*Failed.*Preview unavailable/,
      }),
    )
    .toBeInTheDocument();
  await expect.element(group).toHaveAttribute("aria-expanded", "false");
  await expect.element(stage).toMatchTextContent("You: Review README");
  await expect
    .element(stage)
    .toMatchTextContent("Assistant: README reviewed. Preview unavailable.");
  async function assertControls(button) {
    const target = button.element().getAttribute("aria-controls");
    expect(target).toBeTruthy();
    await expect.poll(() => site.locator(`[id="${target}"]`).elements().length).toBe(1);
  }
  let read = stage.getByRole("button", { name: /^Read file.*Complete/ });
  const preview = stage.getByRole("button", { name: /^Load preview.*Failed/ });
  await expect.element(read).not.toBeInTheDocument();
  await expect.element(preview).not.toBeInTheDocument();
  await assertControls(group);
  (await group.findElement()).focus();
  await userEvent.tab();
  await expect.element(read).not.toBeInTheDocument();
  await expect.element(group).not.toHaveFocus();
  await userEvent.tab({ shift: true });
  await expect.element(group).toHaveFocus();
  await expect.element(group).toHaveStyle({ "outline-style": "solid" });
  await userEvent.keyboard("{Enter}");
  await expect.element(group).toHaveAttribute("aria-expanded", "true");
  await expect.element(group).toHaveFocus();
  expect(
    read.element().compareDocumentPosition(preview.element()) & Node.DOCUMENT_POSITION_FOLLOWING,
  ).toBeTruthy();
  await userEvent.tab();
  await expect.element(read).toHaveFocus();
  await expect.element(read).toHaveAttribute("aria-expanded", "false");
  expect(read.element().getAttribute("aria-controls")).toBe(null);
  const detail = stage.getByText("Found the local setup instructions.", { exact: true });
  await expect.element(detail).not.toBeInTheDocument();
  await userEvent.keyboard(" ");
  await expect.element(read).toHaveAttribute("aria-expanded", "true");
  await assertControls(read);
  await expect.element(read).toHaveFocus();
  await expect.element(detail).toBeVisible();
  await group.click();
  await expect.element(group).toHaveAttribute("aria-expanded", "false");
  await expect.element(read).not.toBeInTheDocument();
  await expect.element(detail).not.toBeInTheDocument();
  await group.click();
  await expect.element(read).toHaveAttribute("aria-expanded", "true");
  await expect.element(detail).toBeVisible();
  await preview.click();
  await expect
    .element(stage.getByText("The preview server is offline.", { exact: true }))
    .toBeVisible();
  await site.getByRole("link", { name: "中文", exact: true }).click();
  await expect
    .poll(() => frame.contentWindow.location.href)
    .toBe(new URL("chat-tool-calls/", siteUrl).href);
  await expect.element(site.locator("#article")).toMatchTextContent("发送消息体验模拟回复");
  await stage.getByRole("button", { name: "中文" }).click();
  composer = stage.getByRole("textbox", { name: "消息" });
  await composer.fill("检查 README");
  await stage.getByRole("button", { name: "发送" }).click();
  const zhGroup = stage.getByRole("button", { name: /^2 次工具调用/ });
  await expect
    .element(stage.getByRole("button", { name: /^2 次工具调用.*失败.*预览不可用/ }))
    .toBeInTheDocument();
  await page.viewport(320, 860);
  await zhGroup.click();
  expect(stage.element().scrollWidth).toBe(stage.element().clientWidth);
  await expect.element(stage.getByRole("button", { name: /^读取文件.*已完成/ })).toBeVisible();
  await page.viewport(1380, 900);
  await site.locator("#source").fill(`
import { Scroll, Text, View, mount, signal } from "nsh";
import { Button, ChatToolCalls } from "astryx-nsh";

function App() {
  const expanded = signal(false);
  const includeSecondCall = signal(false);
  return (
    <Scroll class="flex-1">
      <View class="p-4 gap-3">
        <ChatToolCalls calls={[]} />
        <ChatToolCalls calls={[{ name: "Read only" }]} language="en" />
        <Button label="Toggle second call" onClick={() => includeSecondCall.set(!includeSecondCall())} />
        <ChatToolCalls
          calls={[
            { key: "streaming", name: "Stream", resultDetail: "Streaming output" },
            ...(includeSecondCall() ? [{ key: "extra", name: "Append" }] : []),
          ]}
          label="Streaming group"
          isExpanded
        />
        <ChatToolCalls
          calls={[{ name: "Compare", additions: 0, deletions: 0 }, { name: "Summarize" }]}
          label="Default-open group"
          language="en"
          defaultIsExpanded
        />
        <ChatToolCalls
          calls={[
            { key: "read", name: "Read", resultDetail: "Fallback", data: "Report" },
            {
              key: "edit", name: "Edit", target: "src/a.rs", additions: 12, deletions: 3,
              resultDetail: "Fallback", data: "Diff",
            },
          ]}
          label="Edited files"
          language="en"
          isExpanded={expanded()}
          defaultIsExpanded
          onExpandedChange={(isExpanded) => expanded.set(isExpanded)}
          renderStats={(call) => <Text>{call.name} stats</Text>}
          renderResultDetail={(call) => <Button label={String(call.data)} />}
        />
      </View>
    </Scroll>
  );
}

mount(App);
`);
  await site.locator("#run").click();
  await expect.element(stage.getByText("Read only", { exact: true })).toBeVisible();
  await expect.element(stage.getByRole("button", { name: /Read only/ })).not.toBeInTheDocument();
  const stream = stage.getByRole("button", { name: /^Stream ·/ });
  await stream.click();
  await expect.element(stream).toHaveAttribute("aria-expanded", "true");
  const toggle = stage.getByRole("button", { name: "Toggle second call" });
  await toggle.click();
  await expect
    .element(stage.getByRole("button", { name: "Streaming group" }))
    .toHaveAttribute("aria-expanded", "true");
  await expect.element(stream).toHaveAttribute("aria-expanded", "true");
  await expect.element(stage.getByText("Streaming output", { exact: true })).toBeVisible();
  await toggle.click();
  await expect
    .element(stage.getByRole("button", { name: "Streaming group" }))
    .not.toBeInTheDocument();
  await expect.element(stream).toHaveAttribute("aria-expanded", "true");
  const defaultGroup = stage.getByRole("button", { name: "Default-open group" });
  await expect.element(defaultGroup).toHaveAttribute("aria-expanded", "true");
  await expect.element(stage.getByText("+0", { exact: true })).toBeVisible();
  await expect.element(stage.getByText("-0", { exact: true })).toBeVisible();
  await defaultGroup.click();
  await expect
    .element(stage.getByRole("button", { name: /^2 tool calls.*Summarize/ }))
    .toHaveAttribute("aria-expanded", "false");
  group = stage.getByRole("button", { name: /^2 tool calls.*Edit/ });
  await expect.element(group).toHaveAttribute("aria-expanded", "false");
  await group.click();
  group = stage.getByRole("button", { name: "Edited files" });
  await expect.element(group).toHaveAttribute("aria-expanded", "true");
  await expect.element(stage.getByText("+12", { exact: true })).toBeVisible();
  await expect.element(stage.getByText("-3", { exact: true })).toBeVisible();
  await expect.element(stage.getByText("Read stats", { exact: true })).toBeVisible();
  await expect.element(stage.getByText("Edit stats", { exact: true })).toBeVisible();
  read = stage.getByRole("button", { name: "Read · Complete" });
  await read.click();
  await expect.element(stage.getByRole("button", { name: "Report" })).toBeVisible();
  await stage.getByRole("button", { name: /^Edit.*Complete/ }).click();
  await expect.element(stage.getByRole("button", { name: "Diff" })).toBeVisible();
  await group.click();
  await expect.element(stage.getByRole("button", { name: "Report" })).not.toBeInTheDocument();
});
