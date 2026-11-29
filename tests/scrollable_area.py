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

    # Logical edge values override axis values and use four-point spacing steps.
    source.fill('''import { mount, Text } from "nsh";
import { ScrollableArea } from "astryx-nsh";
mount(() => <ScrollableArea label="Outer padding" width={240} height={100} padding={4}>
  <ScrollableArea label="Bleeding viewport" height={80} isFullBleed padding={2}
    paddingInline={3} paddingInlineStart={1}>
    <Text>Padding marker</Text>
  </ScrollableArea>
</ScrollableArea>);''')
    page.locator("#run").click()
    outer = stage.get_by_role("group", name="Outer padding")
    inner = stage.get_by_role("group", name="Bleeding viewport")
    marker = stage.get_by_text("Padding marker", exact=True)
    expect(marker).to_be_visible()
    outer_box, inner_box, marker_box = outer.bounding_box(), inner.bounding_box(), marker.bounding_box()
    assert outer_box and inner_box and marker_box
    assert abs(inner_box["x"] - outer_box["x"]) <= 1
    assert abs(inner_box["width"] - outer_box["width"]) <= 1
    assert abs(inner_box["y"] - outer_box["y"]) <= 1
    assert abs(marker_box["x"] - inner_box["x"] - 4) <= 1
    assert abs(marker_box["y"] - inner_box["y"] - 8) <= 1

    source.fill(original)
    page.locator("#run").click()
    page.get_by_role("link", name="Open in Playground").click()
    expect(page.get_by_role("combobox", name="Example")).to_have_value("ScrollableArea")
    expect(activity).to_be_visible()
    print("Bilingual routes, named viewports, keyboard and wheel, focus retention, fit and overflow passed")
    browser.close()
