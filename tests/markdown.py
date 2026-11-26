"""Exercise Markdown in the served bilingual documentation site."""
import json
import os
from urllib.parse import urljoin

from playwright.sync_api import expect, sync_playwright

site_url = os.environ.get("SITE_URL", "http://127.0.0.1:4173/").rstrip("/") + "/"

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.environ.get("CHROMIUM") or None)
    page = browser.new_page(permissions=["clipboard-read", "clipboard-write"])
    page.goto(urljoin(site_url, "en/markdown/"))
    stage = page.locator("#stage")
    source = page.locator("#source")
    link = stage.get_by_role("link", name="setup guide")
    copy = stage.get_by_role("button", name="Copy code")
    expect(stage.get_by_role("heading", name="Workspace notes", level=1)).to_be_visible(
        timeout=30000
    )
    expect(page.locator("#article")).to_contain_text("interface MarkdownProps")
    source.focus()
    page.keyboard.press("Tab")
    expect(link).to_be_focused()
    page.keyboard.press("Enter")
    expect(stage).to_contain_text("Selected link: https://example.com/setup")
    expect(page).to_have_url(urljoin(site_url, "en/markdown/"))

    page.keyboard.press("Tab")
    expect(copy).to_be_focused()
    page.keyboard.press("Enter")
    page.wait_for_function(
        'async () => (await navigator.clipboard.readText()) === "nsh check playground"'
    )
    page.keyboard.press("Shift+Tab")
    expect(link).to_be_focused()

    stage.get_by_role("button", name="Preview streaming").click()
    expect(stage).to_contain_text("Receiving results")
    stage.get_by_role("button", name="Reset notes").click()
    expect(stage).not_to_contain_text("Receiving results")

    page.get_by_role("link", name="中文", exact=True).click()
    expect(page).to_have_url(urljoin(site_url, "markdown/"))
    expect(page.locator("#article")).to_contain_text("围栏代码")
    page.get_by_role("link", name="在 Playground 中打开").click()
    expect(page.get_by_role("combobox", name="示例")).to_have_value("Markdown")
    expect(stage.get_by_role("heading", name="Workspace notes", level=1)).to_be_visible()

    content = """## Review

- [x] Review complete

| File | Result | Reviewer | Time |
| --- | --- | --- | --- |
| notes.md | Ready | Lee | 10:00 |

[Local file](file:///notes.md) ![Image description](data:image/png,empty)
"""
    source.fill(
        'import { mount, Scroll } from "nsh";\n'
        'import { Markdown } from "astryx-nsh";\n'
        f'mount(() => <Scroll class="flex-1"><Markdown source={{{json.dumps(content)}}} /></Scroll>);'
    )
    page.locator("#run").click()
    expect(stage.get_by_role("heading", name="Review", level=2)).to_be_visible()
    expect(stage.get_by_role("checkbox", name="Review complete")).to_be_checked()
    table = stage.get_by_role("table")
    expect(table.get_by_role("columnheader", name="File")).to_be_visible()
    expect(table.get_by_role("cell", name="notes.md")).to_be_visible()
    expect(stage).to_contain_text("Image description")
    expect(stage.get_by_role("link", name="Local file")).to_have_count(0)

    viewport = stage.get_by_role("region", name="File, Result, Reviewer, Time")
    assert viewport.evaluate("element => element.tabIndex") == -1
    page.set_viewport_size({"width": 320, "height": 800})
    expect(viewport).to_have_attribute("tabindex", "0")
    viewport.focus()
    page.keyboard.press("ArrowRight")
    page.wait_for_function(
        """() => [...document.querySelectorAll('#stage [role="region"]')]
            .some(viewport => viewport.scrollLeft > 0)"""
    )
    print("Markdown keyboard, clipboard, streaming, bilingual routing and GFM rendering passed")
    browser.close()
