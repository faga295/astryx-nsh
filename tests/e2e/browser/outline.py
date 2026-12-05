"""Verify Outline's document links, focus hand-off and scroll tracking in WASM."""
import os
from urllib.parse import urljoin
from playwright.sync_api import expect, sync_playwright

site = os.environ.get("SITE_URL", "http://127.0.0.1:4173/").rstrip("/") + "/"
with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.environ.get("CHROMIUM") or None)
    page = browser.new_page(reduced_motion="reduce")
    page.goto(urljoin(site, "en/outline/"))
    stage = page.locator("#stage")
    nav = stage.get_by_role("navigation", name="Guide contents")
    expect(nav).to_be_visible(timeout=30000)
    links = nav.get_by_role("link")
    expect(links).to_have_count(3)
    expect(links.first).to_have_attribute("aria-current", "location")
    last = nav.get_by_role("link", name="Keyboard shortcuts")
    links.first.focus()
    page.keyboard.press("Tab")
    expect(links.nth(1)).to_be_focused()
    page.keyboard.press("Tab")
    expect(last).to_be_focused()
    page.keyboard.press("Space")
    expect(stage.get_by_text("Reading shortcuts", exact=True)).to_be_visible()
    expect(stage.get_by_role("heading", name="Keyboard shortcuts")).to_be_focused()
    assert stage.get_by_role("heading", name="Keyboard shortcuts").evaluate("el=>el.tabIndex") == -1
    expect(last).to_have_attribute("aria-current", "location")
    expect(page).to_have_url(urljoin(site,"en/outline/#shortcuts"))
    viewport = stage.locator(".nsh-scroll").last
    viewport.evaluate("el=>el.scrollTo({top:0})")
    expect(links.first).to_have_attribute("aria-current", "location")
    middle = nav.get_by_role("link", name="Installation")
    # The scroll viewport starts below the navigation and status text.
    # A middle scroll must compare heading bounds to that viewport's origin.
    viewport.evaluate("el=>el.scrollTo({top:150})")
    expect(middle).to_have_attribute("aria-current", "location")
    viewport.evaluate("el=>el.scrollTo({top:0})")
    expect(links.first).to_have_attribute("aria-current", "location")
    middle.focus()
    page.keyboard.press("Enter")
    expect(stage.get_by_text("Reading installation", exact=True)).to_be_visible()
    panel = stage.get_by_role("group", name="Installation", exact=True)
    expect(panel).to_be_focused()
    expect(middle).to_have_attribute("aria-current", "location")
    page.keyboard.press("Tab")
    expect(panel.get_by_role("button", name="Check installation")).to_be_focused()
    page.keyboard.press("Enter")
    expect(stage.get_by_text("Installation checked", exact=True)).to_be_visible()
    # Recompile the actual example with a fixed header inset, then exercise a
    # controlled outline that lets the caller own scrolling.
    editor = page.locator("#source")
    example = editor.input_value()
    editor.fill(example.replace('density="compact"', 'density="compact" offset={32}'))
    page.locator("#run").click()
    expect(stage.get_by_text("Choose a section", exact=True)).to_be_visible()
    middle.click()
    expect(stage.get_by_text("Reading installation", exact=True)).to_be_visible()
    expect(panel).to_be_focused()
    page.wait_for_function("el=>Math.abs(el.scrollTop-108)<2", arg=viewport.element_handle())
    editor.fill(example.replace('density="compact"',
        'density="compact" activeId="overview" hasScrollOnClick={false}'))
    page.locator("#run").click()
    expect(stage.get_by_text("Choose a section", exact=True)).to_be_visible()
    last.click()
    expect(stage.get_by_text("Reading shortcuts", exact=True)).to_be_visible()
    expect(links.first).to_have_attribute("aria-current", "location")
    assert viewport.evaluate("el=>el.scrollTop") == 0
    browser.close()
    print("Outline keyboard, heading focus, URL history, offset, controlled navigation and manual scroll tracking passed.")
