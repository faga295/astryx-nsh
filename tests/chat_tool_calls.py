"""Exercise ChatToolCalls in the served WASM playground. Run after scripts/site."""

import os
import re
from urllib.parse import urljoin

from playwright.sync_api import expect, sync_playwright

site_url = os.environ.get("SITE_URL", "http://127.0.0.1:4173/").rstrip("/") + "/"

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.environ.get("CHROMIUM") or None)
    page = browser.new_page(viewport={"width": 1380, "height": 900})
    page.goto(urljoin(site_url, "en/chat-tool-calls/"))
    stage = page.locator("#stage")
    expect(page.locator("#article")).to_contain_text("ChatToolCallsProps")
    expect(page.locator("#article")).to_contain_text("chat_tool_calls")
    composer = stage.get_by_role("textbox", name="Message")
    expect(composer).to_be_visible(timeout=30000)
    assert stage.get_by_role("button", name=re.compile("tool calls")).count() == 0
    composer.fill("Review README")
    composer.press("Enter")

    group = stage.get_by_role("button", name=re.compile("^2 tool calls"))
    expect(group).to_have_accessible_name(re.compile("Load preview.*Pending"))
    expect(group).to_have_accessible_name(re.compile("Load preview.*Running"))
    expect(group).to_have_accessible_name(re.compile("Load preview.*Failed.*Preview unavailable"))
    expect(group).to_have_attribute("aria-expanded", "false")
    expect(stage).to_contain_text("You: Review README")
    expect(stage).to_contain_text("Assistant: README reviewed. Preview unavailable.")

    def assert_controls(button):
        target = button.get_attribute("aria-controls")
        assert target
        expect(page.locator(f'[id="{target}"]')).to_have_count(1)

    read = stage.get_by_role("button", name=re.compile("^Read file.*Complete"))
    preview = stage.get_by_role("button", name=re.compile("^Load preview.*Failed"))
    expect(read).to_have_count(0)
    expect(preview).to_have_count(0)
    assert_controls(group)

    group.focus()
    page.keyboard.press("Tab")
    expect(read).to_have_count(0)
    expect(group).not_to_be_focused()
    page.keyboard.press("Shift+Tab")
    expect(group).to_be_focused()
    expect(group).to_have_css("outline-style", "solid")
    page.keyboard.press("Enter")
    expect(group).to_have_attribute("aria-expanded", "true")
    expect(group).to_be_focused()
    assert read.evaluate("(read, preview) => !!(read.compareDocumentPosition(preview) & Node.DOCUMENT_POSITION_FOLLOWING)", preview.element_handle())

    page.keyboard.press("Tab")
    expect(read).to_be_focused()
    expect(read).to_have_attribute("aria-expanded", "false")
    assert read.get_attribute("aria-controls") is None
    detail = stage.get_by_text("Found the local setup instructions.", exact=True)
    expect(detail).to_have_count(0)
    page.keyboard.press("Space")
    expect(read).to_have_attribute("aria-expanded", "true")
    assert_controls(read)
    expect(read).to_be_focused()
    expect(detail).to_be_visible()

    group.click()
    expect(group).to_have_attribute("aria-expanded", "false")
    expect(read).to_have_count(0)
    expect(detail).to_have_count(0)
    group.click()
    expect(read).to_have_attribute("aria-expanded", "true")
    expect(detail).to_be_visible()
    preview.click()
    expect(stage.get_by_text("The preview server is offline.", exact=True)).to_be_visible()

    page.get_by_role("link", name="中文", exact=True).click()
    expect(page).to_have_url(urljoin(site_url, "chat-tool-calls/"))
    expect(page.locator("#article")).to_contain_text("发送消息体验模拟回复")
    stage.get_by_role("button", name="中文").click()
    composer = stage.get_by_role("textbox", name="消息")
    composer.fill("检查 README")
    stage.get_by_role("button", name="发送").click()
    zh_group = stage.get_by_role("button", name=re.compile("^2 次工具调用"))
    expect(zh_group).to_have_accessible_name(re.compile("失败.*预览不可用"))

    page.set_viewport_size({"width": 320, "height": 860})
    zh_group.click()
    assert stage.evaluate("(stage) => stage.scrollWidth === stage.clientWidth")
    expect(stage.get_by_role("button", name=re.compile("^读取文件.*已完成"))).to_be_visible()

    page.set_viewport_size({"width": 1380, "height": 900})
    page.locator("#source").fill("""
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
""")
    page.locator("#run").click()
    expect(stage.get_by_text("Read only", exact=True)).to_be_visible()
    expect(stage.get_by_role("button", name=re.compile("Read only"))).to_have_count(0)
    stream = stage.get_by_role("button", name=re.compile("^Stream ·"))
    stream.click()
    expect(stream).to_have_attribute("aria-expanded", "true")
    toggle = stage.get_by_role("button", name="Toggle second call")
    toggle.click()
    expect(stage.get_by_role("button", name="Streaming group")).to_have_attribute("aria-expanded", "true")
    expect(stream).to_have_attribute("aria-expanded", "true")
    expect(stage.get_by_text("Streaming output", exact=True)).to_be_visible()
    toggle.click()
    expect(stage.get_by_role("button", name="Streaming group")).to_have_count(0)
    expect(stream).to_have_attribute("aria-expanded", "true")
    default_group = stage.get_by_role("button", name="Default-open group")
    expect(default_group).to_have_attribute("aria-expanded", "true")
    expect(stage.get_by_text("+0", exact=True)).to_be_visible()
    expect(stage.get_by_text("-0", exact=True)).to_be_visible()
    default_group.click()
    expect(stage.get_by_role("button", name=re.compile("^2 tool calls.*Summarize"))).to_have_attribute(
        "aria-expanded", "false"
    )
    group = stage.get_by_role("button", name=re.compile("^2 tool calls.*Edit"))
    expect(group).to_have_attribute("aria-expanded", "false")
    group.click()
    group = stage.get_by_role("button", name="Edited files")
    expect(group).to_have_attribute("aria-expanded", "true")
    expect(stage.get_by_text("+12", exact=True)).to_be_visible()
    expect(stage.get_by_text("-3", exact=True)).to_be_visible()
    expect(stage.get_by_text("Read stats", exact=True)).to_be_visible()
    expect(stage.get_by_text("Edit stats", exact=True)).to_be_visible()
    read = stage.get_by_role("button", name="Read · Complete")
    read.click()
    expect(stage.get_by_role("button", name="Report")).to_be_visible()
    stage.get_by_role("button", name=re.compile("^Edit.*Complete")).click()
    expect(stage.get_by_role("button", name="Diff")).to_be_visible()
    group.click()
    expect(stage.get_by_role("button", name="Report")).to_have_count(0)

    print("ChatToolCalls: send, pending/running/results, expansion, focus, semantics, narrow layout, bilingual docs")
    browser.close()
