"""Verify resize handle in the built Chromium playground."""

import os
from urllib.parse import urljoin

from playwright.sync_api import expect, sync_playwright

site_url = os.environ.get("SITE_URL", "http://127.0.0.1:4173/").rstrip("/") + "/"

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.environ.get("CHROMIUM") or None)
    page = browser.new_page(viewport={"width": 1380, "height": 900})
    stage = page.locator("#stage")
    source = page.locator("#source")
    run = page.locator("#run")
    reset = page.locator("#reset")

    page.goto(urljoin(site_url, "en/resize-handle/"))
    sidebar = stage.get_by_role("slider", name="Sidebar width")
    console = stage.get_by_role("slider", name="Console height")
    expect(sidebar).to_have_attribute("aria-valuenow", "120", timeout=30000)
    expect(sidebar).to_have_attribute("aria-valuemin", "80")
    expect(sidebar).to_have_attribute("aria-valuemax", "180")
    expect(sidebar).to_have_attribute("aria-orientation", "horizontal")
    expect(console).to_have_attribute("aria-orientation", "vertical")
    source.focus()
    page.keyboard.press("Tab")
    expect(sidebar).to_be_focused()
    expect(sidebar).to_have_css("outline-width", "2px")
    page.keyboard.press("ArrowDown")
    expect(sidebar).to_have_attribute("aria-valuenow", "120")
    page.keyboard.press("ArrowRight")
    expect(sidebar).to_have_attribute("aria-valuenow", "130")
    expect(stage).to_contain_text("Sidebar: 130")
    page.keyboard.press("Shift+ArrowRight")
    expect(sidebar).to_have_attribute("aria-valuenow", "180")
    page.keyboard.press("Home")
    expect(sidebar).to_have_attribute("aria-valuenow", "80")
    page.keyboard.press("Tab")
    expect(console).to_be_focused()
    page.keyboard.press("ArrowUp")
    expect(console).to_have_attribute("aria-valuenow", "74")
    page.keyboard.press("End")
    expect(console).to_have_attribute("aria-valuenow", "96")

    grip = sidebar.bounding_box()
    assert grip is not None
    x = grip["x"] + grip["width"] / 2
    y = grip["y"] + grip["height"] / 2
    page.mouse.move(x, y)
    page.mouse.down()
    page.mouse.move(x + 45, y + 14, steps=5)
    expect(sidebar).to_have_attribute("aria-valuenow", "125")
    page.mouse.move(x + 160, y, steps=5)
    expect(sidebar).to_have_attribute("aria-valuenow", "180")
    page.mouse.move(x + 25, y, steps=5)
    page.mouse.up()
    expect(sidebar).to_have_attribute("aria-valuenow", "105")
    expect(stage).to_contain_text("Sidebar: 105")

    example = source.input_value()
    disabled_example = example.replace('label="Sidebar width"', 'label="Sidebar width" isDisabled')
    assert disabled_example != example
    source.fill(disabled_example)
    run.click()
    expect(sidebar).to_be_disabled()
    source.focus()
    page.keyboard.press("Tab")
    expect(console).to_be_focused()
    grip = sidebar.bounding_box()
    assert grip is not None
    x = grip["x"] + grip["width"] / 2
    y = grip["y"] + grip["height"] / 2
    page.mouse.move(x, y)
    page.mouse.down()
    page.mouse.move(x + 45, y, steps=5)
    page.mouse.up()
    expect(sidebar).to_have_attribute("aria-valuenow", "120")
    reset.click()
    expect(sidebar).to_be_enabled()
    page.get_by_role("link", name="中文", exact=True).click()
    expect(page).to_have_url(urljoin(site_url, "resize-handle/"))
    expect(page.locator("#article")).to_contain_text("用 Tab 移到手柄")
    expect(page.locator("#article")).to_contain_text("ResizeHandleProps")
    expect(sidebar).to_be_visible()
    print("Resize Handle drag, bounds, keyboard, focus, disabled state, ARIA and bilingual docs passed")

    browser.close()
