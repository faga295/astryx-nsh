"""Verify keyboard scrolling in the built Stack playground."""

import os
from urllib.parse import urljoin

from playwright.sync_api import expect, sync_playwright

site_url = os.environ.get("SITE_URL", "http://127.0.0.1:4173/").rstrip("/") + "/"

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.environ.get("CHROMIUM") or None)
    page = browser.new_page(viewport={"width": 1380, "height": 900})
    page.goto(urljoin(site_url, "en/playground/?sample=Stack"))
    stage = page.locator("#stage")
    toggle = stage.get_by_role("button", name="Toggle scrolling", exact=True)
    expect(toggle).to_be_visible(timeout=30000)

    viewports = [
        ("Vertical viewport", "Stack viewport end", "End", "scrollTop"),
        ("Item viewport", "Item viewport end", "End", "scrollTop"),
        ("Horizontal viewport", "Horizontal end", "ArrowRight", "scrollLeft"),
    ]

    toggle.focus()
    page.keyboard.press("Enter")
    for name, _, _, _ in viewports:
        expect(stage.get_by_role("group", name=name, exact=True)).to_have_count(0)

    page.keyboard.press("Enter")
    fitting = stage.get_by_role("group", name="Fitting viewport", exact=True)
    expect(fitting).not_to_have_attribute("tabindex", "0")
    for name, child, key, offset in viewports:
        viewport = stage.get_by_role("group", name=name, exact=True)
        page.keyboard.press("Tab")
        expect(viewport).to_be_focused()
        assert viewport.evaluate("(el, offset) => el[offset]", offset) == 0
        page.keyboard.press(key)
        page.wait_for_function(
            "({ name, offset }) => document.activeElement?.getAttribute('aria-label') === name"
            " && document.activeElement[offset] > 0",
            arg={"name": name, "offset": offset},
        )
        page.keyboard.press("Tab")
        expect(stage.get_by_role("button", name=child, exact=True)).to_be_focused()

    browser.close()
