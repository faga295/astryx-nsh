"""Verify popover in the built Chromium playground."""

import os
from urllib.parse import urljoin

from playwright.sync_api import expect, sync_playwright

site_url = os.environ.get("SITE_URL", "http://127.0.0.1:4173/").rstrip("/") + "/"

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.environ.get("CHROMIUM") or None)
    page = browser.new_page(viewport={"width": 1380, "height": 900})
    stage = page.locator("#stage")

    page.goto(urljoin(site_url, "en/popover/"))
    filters = stage.get_by_role("button", name="Filters", exact=True)
    panel = stage.get_by_role("dialog", name="Project filters")
    archived = panel.get_by_role("checkbox", name="Include archived")
    refresh = stage.get_by_role("button", name="Refresh")
    expect(filters).to_have_attribute("aria-expanded", "false", timeout=30000)
    filters.focus()
    page.keyboard.press("Enter")
    expect(panel).to_be_focused()
    expect(filters).to_have_attribute("aria-expanded", "true")
    assert filters.get_attribute("aria-controls") == panel.get_attribute("id")
    assert panel.get_attribute("id")
    trigger_bounds = filters.bounding_box()
    panel_bounds = panel.bounding_box()
    assert abs(panel_bounds["x"] - trigger_bounds["x"]) < 2
    assert abs(panel_bounds["y"] - trigger_bounds["y"] - trigger_bounds["height"] - 6) < 2
    page.keyboard.press("Tab")
    expect(archived).to_be_focused()
    page.keyboard.press("Space")
    expect(archived).to_be_checked()
    page.keyboard.press("Escape")
    expect(panel).to_have_count(0)
    expect(filters).to_be_focused()
    page.keyboard.press("Space")
    panel.get_by_role("button", name="Done").click()
    expect(panel).to_have_count(0)
    expect(filters).to_be_focused()
    expect(stage).to_contain_text("Showing all projects")
    page.keyboard.press("Enter")
    expect(panel).to_be_focused()
    refresh.click()
    expect(panel).to_have_count(0)
    expect(filters).to_be_focused()
    page.keyboard.press("Enter")
    expect(panel).to_be_focused()
    refresh.focus()
    refresh.click()
    expect(panel).to_have_count(0)
    expect(refresh).to_be_focused()
    expect(stage).to_contain_text("Refreshes: 2")
    expect(filters).to_have_attribute("aria-expanded", "false")

    details = stage.get_by_role("button", name="Details")
    details_panel = stage.get_by_role("dialog", name="View details")
    trigger_bounds = details.bounding_box()
    details.click()
    expect(details_panel).to_be_visible()
    panel_bounds = details_panel.bounding_box()
    assert abs(panel_bounds["y"] + panel_bounds["height"] + 6 - trigger_bounds["y"]) < 2
    assert abs(panel_bounds["x"] + panel_bounds["width"] - trigger_bounds["x"] - trigger_bounds["width"]) < 2
    page.keyboard.press("Escape")
    expect(details_panel).to_have_count(0)
    page.get_by_role("link", name="中文", exact=True).click()
    expect(page).to_have_url(urljoin(site_url, "popover/"))
    expect(page.locator("#article")).to_contain_text("Filters 通过 isOpen 和 onOpenChange")
    expect(page.locator("#article")).to_contain_text("PopoverProps")
    print("Popover: anchor and edge flip, keyboard, outside click, focus, ARIA and bilingual docs passed")

    browser.close()
