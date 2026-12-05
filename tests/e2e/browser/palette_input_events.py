"""Verify caller cancellation and focus events on a mounted palette field."""
import argparse
import re
from playwright.sync_api import expect
from helpers.installed_sample import installed_sample

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--require-ime-229-shortcuts", action="store_true",
                    help="also check a key reported as IME solely through the legacy code 229")
args = parser.parse_args()

with installed_sample("tests/e2e/fixtures/PaletteInputEvents.tsx") as page:
    field = page.get_by_role("combobox", name="Filter files")
    choice = page.get_by_role("option", name="Open file")
    expect(choice).to_be_visible()
    saved = page.get_by_role("option", name="Save file")
    expect(saved).to_have_attribute("id", re.compile(".+"))
    expect(field).to_have_attribute("aria-activedescendant", saved.get_attribute("id"))
    field.focus()
    expect(page.get_by_text("Focused []", exact=True)).to_be_visible()
    def keys(*names):
        expect(page.get_by_text("Keys [" + ",".join(names) + "]", exact=True)).to_have_count(1)

    field.press("ArrowUp")
    keys("ArrowUp")
    expect(field).to_have_attribute("aria-activedescendant", saved.get_attribute("id"))
    field.press("Escape")
    keys("ArrowUp", "Escape")
    expect(field).to_be_focused()
    field.press("Enter")
    keys("ArrowUp", "Escape", "Enter")
    expect(page.get_by_text("Chosen none", exact=True)).to_be_visible()
    field.fill("files")
    allow = page.get_by_role("button", name="Allow keys")
    allow.focus()
    expect(allow).to_be_focused()
    allow.click()
    expect(page.get_by_text("Blurred [files]", exact=True)).to_be_visible()
    field.focus()
    expect(page.get_by_text("Focused [files]", exact=True)).to_be_visible()
    field.press("ArrowDown")
    expect(choice).to_have_attribute("id", re.compile(".+"))
    expect(field).to_have_attribute("aria-activedescendant", choice.get_attribute("id"))
    field.dispatch_event("compositionstart", {"data": "文"})
    for key in ("ArrowDown", "Escape", "Enter"):
        field.dispatch_event("keydown", {"key": key, "code": key, "isComposing": True, "keyCode": 229})
    field.dispatch_event("compositionend", {"data": ""})
    expect(field).to_be_focused()
    expect(page.get_by_text("Chosen none", exact=True)).to_be_visible()
    expect(field).to_have_attribute("aria-activedescendant", choice.get_attribute("id"))
    if args.require_ime_229_shortcuts:
        # An ordinary End provides a delivery barrier after the synthetic IME key.
        field.dispatch_event("keydown", {"key": "ArrowDown", "code": "ArrowDown", "keyCode": 229})
        field.press("End")
        expect(page.get_by_text(re.compile(r"^Keys \[.*End\]$"))).to_have_count(1)
        active = field.evaluate("""field => field.getRootNode()
            .getElementById(field.getAttribute("aria-activedescendant"))?.textContent""")
        assert active == "Open file", f"IME 229-only ArrowDown moved the highlight from Open file to {active!r}"
    field.press("Enter")
    expect(field).to_have_count(0)
    expect(page.get_by_text("Chosen open", exact=True)).to_be_visible()
    expect(page.get_by_text(re.compile(r"^Keys \[.*Enter\]$"))).to_have_count(1)
    standalone = page.get_by_role("textbox", name="Standalone search")
    standalone.press("x")
    expect(standalone).to_have_value("x")
    # Home and End are platform editing commands. Left and Right move the
    # caret one character in both macOS Chromium and other desktop browsers.
    standalone.press("Home")
    standalone.press("End")
    standalone.evaluate("field => field.setSelectionRange(1, 1)")
    standalone.press("ArrowLeft")
    expect(standalone).to_be_focused()
    assert standalone.evaluate("field => field.selectionStart") == 0
    standalone.press("ArrowRight")
    assert standalone.evaluate("field => field.selectionStart") == 1
    standalone.press("Backspace")
    expect(standalone).to_have_value("")
    standalone.press("Shift+Tab")
    expect(standalone).not_to_be_focused()
    expect(page.get_by_text("Standalone keys [x,Home,End,ArrowLeft,ArrowRight,Backspace,Tab+Shift]", exact=True)).to_have_count(1)
    page.get_by_role("button", name="Open modal").click()
    dialog = page.get_by_role("dialog", name="Command palette")
    modal_field = dialog.get_by_role("combobox", name="Filter files")
    expect(modal_field).to_be_focused()
    modal_field.press("Escape")
    keys("Escape")
    expect(dialog).to_be_visible()
    dialog.get_by_role("button", name="Allow dismissal").click()
    modal_field.press("Escape")
    expect(dialog).to_have_count(0)
print("Caller cancellation, focus values, IME ownership and normal keyboard selection passed.")
