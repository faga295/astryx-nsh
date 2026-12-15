"""Playwright Chromium E2E parity flows for Wave 6-B.

Covers TransferList & TransferListSelector (#143), BottomSheetSwitcher (#145),
PowerSearchFilterEditor & PowerSearchToken (#147), and
MarkdownPluginNodeRenderer (#148).
"""

import os
from urllib.parse import urljoin

from playwright.sync_api import expect, sync_playwright

SITE_URL = os.environ.get("SITE_URL", "http://127.0.0.1:4173/").rstrip("/") + "/"


def wait_ready(page) -> None:
    page.wait_for_selector("#status[data-state='ready']", timeout=30000)
    page.wait_for_timeout(120)


def set_mode(page, mode: str) -> None:
    page.evaluate(
        f"document.documentElement.dataset.mode = '{mode}';"
        "window.dispatchEvent(new Event('astryx-appearance-change'));"
    )
    page.wait_for_timeout(150)


def assert_readable_in_dark(page, text_locator, label: str) -> None:
    color = text_locator.evaluate("el => getComputedStyle(el).color")
    nums = [int(x) for x in color.replace("rgba(", "").replace("rgb(", "").replace(")", "").split(",")[:3]]
    assert max(nums) > 120, f"{label} must remain readable in dark mode: {color}"


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.environ.get("CHROMIUM") or None)
    context = browser.new_context(viewport={"width": 1280, "height": 900})
    page = context.new_page()
    errors: list[str] = []
    page.on("pageerror", lambda err: errors.append(str(err)))

    # ------------------------------------------------------------------
    # #143 TransferList: transfer, reorder, search, bulk clear, dark mode
    # ------------------------------------------------------------------
    page.goto(urljoin(SITE_URL, "en/transfer-list/"))
    wait_ready(page)
    set_mode(page, "light")
    stage = page.locator("#stage")
    expect(stage.get_by_text("name, status", exact=True)).to_be_visible()
    stage.get_by_role("button", name="Add Owner").click()
    expect(stage.get_by_text("name, status, owner", exact=True)).to_be_visible()
    stage.get_by_role("button", name="Move up Owner").click()
    expect(stage.get_by_text("name, owner, status", exact=True)).to_be_visible()
    stage.get_by_role("button", name="Add Team").click()
    expect(stage.get_by_text("name, owner, status, team", exact=True)).to_be_visible()

    search = stage.locator('input[aria-label="Search Visible columns"]')
    search.click()
    page.keyboard.type("team")
    page.wait_for_timeout(120)
    focused = page.evaluate(
        "() => document.activeElement === document.querySelector('#stage input[aria-label=\"Search Visible columns\"]')"
    )
    assert focused, "typing in TransferList search must keep the input focused"
    expect(stage.get_by_role("button", name="Remove Team")).to_be_visible()
    expect(stage.get_by_role("button", name="Remove Status")).to_have_count(0)
    search.fill("")
    page.wait_for_timeout(120)
    expect(stage.get_by_role("button", name="Remove Status")).to_be_visible()

    stage.get_by_role("button", name="Clear", exact=True).click()
    page.wait_for_timeout(120)
    expect(stage.get_by_role("button", name="Remove Owner")).to_have_count(0)
    expect(stage.get_by_role("button", name="Add Name")).to_be_visible()

    stage.get_by_role("button", name="Add all").click()
    page.wait_for_timeout(120)
    expect(stage.get_by_text("name, status, owner, team, priority", exact=True)).to_be_visible()
    set_mode(page, "dark")
    assert_readable_in_dark(page, stage.get_by_text("name, status, owner, team, priority", exact=True), "TransferList summary")
    assert_readable_in_dark(page, stage.get_by_role("button", name="Add all"), "TransferList Add all")
    set_mode(page, "light")

    # ------------------------------------------------------------------
    # #143 TransferListSelector: staged draft, reorder, Apply/Cancel/Escape
    # ------------------------------------------------------------------
    page.goto(urljoin(SITE_URL, "en/transfer-list-selector/"))
    wait_ready(page)
    stage = page.locator("#stage")
    trigger = stage.get_by_role("combobox", name="Visible fields")
    expect(trigger).to_contain_text("2 selected")
    expect(stage.get_by_text("name, status", exact=True)).to_be_visible()

    trigger.click()
    page.wait_for_timeout(150)
    stage.get_by_role("button", name="Add Team").click()
    expect(stage.get_by_role("button", name="Remove Team")).to_be_visible()
    stage.get_by_role("button", name="Move up Team").click()
    # A staged reorder must stay in the draft until Apply.
    expect(stage.get_by_text("name, status", exact=True)).to_be_visible()
    expect(trigger).to_contain_text("2 selected")
    stage.get_by_role("button", name="Cancel").click()
    page.wait_for_timeout(150)
    expect(stage.get_by_text("name, status", exact=True)).to_be_visible()
    expect(trigger).to_contain_text("2 selected")

    trigger.click()
    page.wait_for_timeout(150)
    stage.get_by_role("button", name="Add Team").click()
    expect(stage.get_by_role("button", name="Remove Team")).to_be_visible()
    stage.get_by_role("button", name="Move up Team").click()
    stage.get_by_role("button", name="Apply").click()
    page.wait_for_timeout(180)
    expect(stage.get_by_text("name, team, status", exact=True)).to_be_visible()
    expect(trigger).to_contain_text("3 selected")

    # Cancel discards a staged draft
    trigger.click()
    page.wait_for_timeout(150)
    stage.get_by_role("button", name="Add Owner").click()
    expect(stage.get_by_role("button", name="Remove Owner")).to_be_visible()
    stage.get_by_role("button", name="Cancel").click()
    page.wait_for_timeout(150)
    expect(stage.get_by_text("name, team, status", exact=True)).to_be_visible()
    expect(trigger).to_contain_text("3 selected")

    # Escape dismisses a staged draft
    trigger.click()
    page.wait_for_timeout(150)
    stage.get_by_role("button", name="Add Owner").click()
    expect(stage.get_by_role("button", name="Remove Owner")).to_be_visible()
    page.keyboard.press("Escape")
    page.wait_for_timeout(150)
    expect(stage.get_by_text("name, team, status", exact=True)).to_be_visible()
    expect(trigger).to_contain_text("3 selected")

    # ------------------------------------------------------------------
    # #145 BottomSheetSwitcher: single dialog/scrim, handoff, Escape close
    # ------------------------------------------------------------------
    page.goto(urljoin(SITE_URL, "en/bottom-sheet-switcher/"))
    wait_ready(page)
    stage = page.locator("#stage")
    expect(stage.get_by_text("closed", exact=True)).to_be_visible()
    stage.get_by_role("button", name="Start setup").click()
    dialog = stage.get_by_role("dialog", name="Setup details")
    expect(dialog).to_be_visible()
    expect(dialog).to_contain_text("Add the essential information")
    assert stage.get_by_role("dialog").count() == 1, "switcher must expose one dialog"

    dialog.get_by_role("button", name="Continue").click()
    page.wait_for_timeout(80)
    expect(stage.get_by_role("dialog", name="Choose preferences")).to_be_visible()
    expect(stage.get_by_role("dialog")).to_have_count(1)
    # The outgoing panel stays rendered briefly, but must be inert and non-modal.
    expect(stage.get_by_role("dialog", name="Setup details")).to_have_count(0)
    old_panel = stage.locator("[aria-label='Setup details']")
    if old_panel.count() > 0:
        expect(old_panel.first).to_have_css("pointer-events", "none")
        old_tabs = old_panel.locator("[tabindex='0']").count()
        assert old_tabs == 0, f"outgoing panel must be inert, found {old_tabs} tab stops"
    focus_in_new = page.evaluate(
        """() => {
          const dlg = document.querySelector('#stage [role="dialog"][aria-label="Choose preferences"]');
          return Boolean(dlg && dlg.contains(document.activeElement));
        }"""
    )
    assert focus_in_new, "focus must move into the entering sheet on handoff"

    new_dialog = stage.get_by_role("dialog", name="Choose preferences")
    new_dialog.get_by_role("button", name="Continue").click()
    page.wait_for_timeout(80)
    expect(stage.get_by_role("dialog", name="Confirm setup")).to_be_visible()
    expect(stage.get_by_role("dialog")).to_have_count(1)
    stage.get_by_role("dialog", name="Confirm setup").get_by_role("button", name="Done").click()
    page.wait_for_timeout(450)
    expect(stage.get_by_text("closed", exact=True)).to_be_visible()
    expect(stage.get_by_role("dialog")).to_have_count(0)

    # Escape dismisses an info step
    stage.get_by_role("button", name="Start setup").click()
    expect(stage.get_by_role("dialog", name="Setup details")).to_be_visible()
    page.keyboard.press("Escape")
    page.wait_for_timeout(450)
    expect(stage.get_by_text("closed", exact=True)).to_be_visible()
    expect(stage.get_by_role("dialog")).to_have_count(0)

    # Dark mode dialog readability
    set_mode(page, "dark")
    stage.get_by_role("button", name="Start setup").click()
    setup = stage.get_by_role("dialog", name="Setup details")
    expect(setup).to_be_visible()
    assert_readable_in_dark(page, setup.get_by_text("Setup details", exact=True), "BottomSheetSwitcher heading")
    page.keyboard.press("Escape")
    page.wait_for_timeout(450)
    set_mode(page, "light")

    # ------------------------------------------------------------------
    # #147 PowerSearchFilterEditor: edit, save, delete, cancel
    # ------------------------------------------------------------------
    page.goto(urljoin(SITE_URL, "en/power-search-filter-editor/"))
    wait_ready(page)
    stage = page.locator("#stage")
    expect(stage.get_by_text("Ready", exact=True)).to_be_visible()
    value = stage.get_by_role("textbox", name="Value")
    expect(value).to_have_value("open")
    value.fill("closed")
    stage.get_by_role("button", name="Save").click()
    expect(stage.get_by_text("Saved", exact=True)).to_be_visible()
    stage.get_by_role("button", name="Cancel").click()
    expect(stage.get_by_text("Cancelled", exact=True)).to_be_visible()
    stage.get_by_role("button", name="Delete").click()
    expect(stage.get_by_text("Deleted", exact=True)).to_be_visible()
    set_mode(page, "dark")
    assert_readable_in_dark(page, stage.get_by_role("button", name="Cancel"), "PowerSearchFilterEditor Cancel")
    set_mode(page, "light")

    # ------------------------------------------------------------------
    # #147 PowerSearchToken: label, bold value, activation and removal
    # ------------------------------------------------------------------
    page.goto(urljoin(SITE_URL, "en/power-search-token/"))
    wait_ready(page)
    stage = page.locator("#stage")
    expect(stage.get_by_text("Status: is", exact=True)).to_be_visible()
    value_span = stage.get_by_text("open", exact=True)
    expect(value_span).to_be_visible()
    weight = value_span.evaluate("el => parseInt(getComputedStyle(el).fontWeight, 10)")
    assert weight >= 600, f"PowerSearchToken value must be bold, got weight {weight}"
    action = stage.get_by_role("button", name="Status: is open", exact=True)
    action.click()
    expect(stage.get_by_text("Activated", exact=True)).to_be_visible()
    stage.get_by_role("button", name="Remove Status: is open").click()
    expect(stage.get_by_text("Removed", exact=True)).to_be_visible()
    set_mode(page, "dark")
    assert_readable_in_dark(page, stage.get_by_text("Status: is", exact=True), "PowerSearchToken label")
    set_mode(page, "light")

    # ------------------------------------------------------------------
    # #148 MarkdownPluginNodeRenderer: custom AST node and fallback source
    # ------------------------------------------------------------------
    page.goto(urljoin(SITE_URL, "en/markdown-plugin-node-renderer/"))
    wait_ready(page)
    stage = page.locator("#stage")
    custom = stage.get_by_text("Custom node: Deployment ready", exact=True)
    fallback = stage.get_by_text("Fallback source text", exact=True)
    expect(custom).to_be_visible()
    expect(fallback).to_be_visible()
    set_mode(page, "dark")
    assert_readable_in_dark(page, custom, "MarkdownPluginNodeRenderer custom node")
    assert_readable_in_dark(page, fallback, "MarkdownPluginNodeRenderer fallback")
    set_mode(page, "light")

    assert not errors, f"page errors: {errors}"
    print("Wave 6-B Chromium E2E passed: TransferList/TransferListSelector, BottomSheetSwitcher, PowerSearchToken/FilterEditor, MarkdownPluginNodeRenderer")
    browser.close()
