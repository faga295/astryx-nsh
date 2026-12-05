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
    replay = stage.get_by_role("button", name="Replay stream")
    expect(replay).to_be_enabled()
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
        'async () => (await navigator.clipboard.readText()) === "nsh check docs/examples"'
    )
    page.keyboard.press("Shift+Tab")
    expect(link).to_be_focused()

    replay.click()
    expect(replay).to_be_disabled()
    heading_is_fading = """() => Array.from(
        document.querySelectorAll('#stage [role="heading"] span'),
        span => getComputedStyle(span).color
    ).some(color => color.startsWith('rgba(') && parseFloat(color.split(',').pop()) < 1)"""
    page.wait_for_function(heading_is_fading)
    expect(link).to_be_visible()
    expect(copy).to_have_count(0)
    expect(replay).to_be_enabled()
    expect(copy).to_be_visible()
    assert not page.evaluate(heading_is_fading)

    page.get_by_role("link", name="中文", exact=True).click()
    expect(page).to_have_url(urljoin(site_url, "markdown/"))
    expect(page.locator("#article")).to_contain_text("围栏代码")
    page.get_by_role("link", name="在 Playground 中打开").click()
    expect(page.get_by_role("combobox", name="示例")).to_have_value("Markdown")
    expect(stage.get_by_role("heading", name="Workspace notes", level=1)).to_be_visible()

    playground_url = page.url
    badge = urljoin(site_url, "markdown-badge.svg")
    page.route(
        badge,
        lambda route: route.fulfill(
            content_type="image/svg+xml",
            body='<svg xmlns="http://www.w3.org/2000/svg" width="48" height="16">'
            '<rect width="48" height="16" fill="green"/></svg>',
        ),
    )
    content = f"""## Review

- [x] Review complete

| File | Result | Reviewer | Time |
| --- | --- | --- | --- |
| notes.md | Ready | Lee | 10:00 |

See https://example.com/review for the review log.

[Local file](file:///notes.md) ![Image description](data:image/png,empty)

[![Build status]({badge})](https://example.com/build)

[Read **![Guide badge]({badge}) the guide**](https://example.com/guide)
"""
    source.fill(
        'import { mount, Scroll, signal, Text } from "nsh";\n'
        'import { Markdown } from "astryx-nsh";\n'
        'const selectedLink = signal("");\n'
        'mount(() => <Scroll class="flex-1">'
        '<Markdown headingLevelStart={3} autolink="gfm" '
        'onLinkClick={href => { selectedLink.set(href); return false; }}>'
        f'{{{json.dumps(content)}}}</Markdown>'
        '<Text>{selectedLink()}</Text></Scroll>);'
    )
    page.locator("#run").click()
    expect(stage.get_by_role("heading", name="Review", level=4)).to_be_visible()
    expect(stage.get_by_role("checkbox", name="Review complete")).to_be_checked()
    table = stage.get_by_role("table")
    expect(table.get_by_role("columnheader", name="File")).to_be_visible()
    expect(table.get_by_role("cell", name="notes.md")).to_be_visible()
    expect(stage).to_contain_text("Image description")
    expect(stage.get_by_role("link", name="Local file")).to_have_count(0)
    expect(stage.get_by_role("link", name="https://example.com/review")).to_be_visible()

    build = stage.get_by_role("link", name="Build status")
    build_image = build.locator("img")
    expect(build_image).to_be_visible()
    expect(build_image).to_have_js_property("naturalWidth", 48)
    expect(build_image).to_have_css("width", "48px")
    build.click()
    expect(stage.get_by_text("https://example.com/build", exact=True)).to_be_visible()
    expect(page).to_have_url(playground_url)

    guide = stage.get_by_role("link", name="Read Guide badge the guide")
    expect(guide.locator("img")).to_be_visible()
    expect(guide).to_contain_text("the guide")
    guide.focus()
    page.keyboard.press("Enter")
    expect(stage.get_by_text("https://example.com/guide", exact=True)).to_be_visible()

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
    source.fill("""
import {mount, Text, View} from 'nsh';
import {Markdown, parseOutlineFromMarkdown, useOutlineFromMarkdown} from 'astryx-nsh';
const body = ['> # Start', '# Start', '## Start', '# !!!'].join('\\n\\n');
const describe = items => items.map(i => i.id + '/' + i.level).join(', ');
mount(() => <View><Text>{describe(parseOutlineFromMarkdown(body))}</Text>
  <Text>{describe(useOutlineFromMarkdown('# The "Best" way'))}</Text>
  <Markdown>{body}</Markdown></View>);
""")
    page.locator("#run").click()
    expect(stage.get_by_text("start/1, start-1/2, section/1", exact=True)).to_be_visible()
    expect(stage.get_by_text("the-best-way/1", exact=True)).to_be_visible()
    expect(stage.get_by_role("heading", name="Start", exact=True)).to_have_count(3)
    print("Markdown keyboard, clipboard, streaming, bilingual routing, linked images, and GFM passed")
    browser.close()
