"""Verify ScrollableArea in the built documentation's Chromium playground."""

import os
from urllib.parse import urljoin

from playwright.sync_api import expect, sync_playwright

site_url = os.environ.get("SITE_URL", "http://127.0.0.1:4173/").rstrip("/") + "/"

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.environ.get("CHROMIUM") or None)
    page = browser.new_page(viewport={"width": 1380, "height": 900})
    page.goto(urljoin(site_url, "scrollable-area/"))
    expect(page.locator("#article")).to_contain_text("Rust 用法")
    expect(page.locator("#article")).to_contain_text("ScrollableAreaProps")
    expect(page.locator("#article")).to_contain_text("scrollable_area(")
    page.get_by_role("link", name="English", exact=True).click()
    expect(page).to_have_url(urljoin(site_url, "en/scrollable-area/"))
    expect(page.locator("#article")).to_contain_text("Rust example")

    stage = page.locator("#stage")
    history = stage.get_by_role("checkbox", name="Show activity history")
    activity = stage.get_by_role("region", name="Workspace activity")
    files = stage.get_by_role("group", name="Open files")
    expect(activity).to_have_attribute("tabindex", "0", timeout=30000)
    expect(files).to_have_attribute("tabindex", "0")

    history.focus()
    page.keyboard.press("Tab")
    expect(activity).to_be_focused()
    expect(activity).to_have_css("outline-width", "2px")
    page.keyboard.press("End")
    page.wait_for_function(
        "el => el.scrollTop > 0 && el.scrollTop + el.clientHeight >= el.scrollHeight - 1",
        arg=activity.element_handle(),
    )
    activity.hover()
    page.mouse.wheel(0, -80)
    page.wait_for_function("el => el.scrollTop === 0", arg=activity.element_handle())
    page.keyboard.press("Tab")
    expect(files).to_be_focused()
    page.keyboard.press("ArrowRight")
    page.wait_for_function("el => el.scrollLeft > 0", arg=files.element_handle())

    # Shrink the content using a pointer move while the viewport has focus.
    source = page.locator("#source")
    original = source.input_value()
    before = '<CheckboxInput label="Show activity history"'
    after = ('<View onMouseEnter={() => showHistory.set(false)}><Text>Clear history</Text></View>\n'
             '      <CheckboxInput label="Show activity history"')
    assert before in original
    source.fill(original.replace(before, after, 1))
    page.locator("#run").click()
    clear = stage.get_by_text("Clear history", exact=True)
    expect(clear).to_be_visible()
    history.focus()
    page.keyboard.press("Tab")
    expect(activity).to_be_focused()
    clear.hover()
    expect(stage.get_by_text("Changes reviewed", exact=True)).to_have_count(0)
    expect(activity).to_be_focused()
    page.keyboard.press("Tab")
    expect(files).to_be_focused()
    expect(activity).not_to_have_attribute("tabindex", "0")
    page.keyboard.press("Shift+Tab")
    expect(history).to_be_focused()
    page.keyboard.press("Space")
    expect(activity).to_have_attribute("tabindex", "0")
    page.keyboard.press("Tab")
    expect(activity).to_be_focused()

    page.get_by_role("link", name="Open in Playground").click()
    expect(page.get_by_role("combobox", name="Example")).to_have_value("ScrollableArea")
    expect(activity).to_be_visible()
    print("Bilingual routes, named viewports, keyboard and wheel, focus retention, fit and overflow passed")
    browser.close()
