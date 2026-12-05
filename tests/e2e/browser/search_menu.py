"""Verify custom dialog menus through both installed search fields."""
import argparse

from playwright.sync_api import expect
from helpers.installed_sample import installed_sample

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--require-dialog-accessibility", action="store_true",
                    help="also check the upstream popup type and external keyboard focus return")
args = parser.parse_args()

with installed_sample("tests/e2e/fixtures/SearchMenu.tsx") as page:
    def role(r, name):
        return page.get_by_role(r, name=name, exact=True)

    field = role("combobox", "Person")
    field.fill("Lucy")
    field.press("ArrowDown")
    expect(page.get_by_role("dialog")).to_have_count(0)
    expect(page.get_by_text("Search requests: 0", exact=True)).to_be_visible()
    role("button", "Open person").click()
    dialog = role("dialog", "Person actions")
    expect(dialog).to_be_focused()
    expect(dialog.get_by_text("Search text: Lucy")).to_be_visible()
    expect(field).to_have_attribute("aria-expanded", "true")
    assert field.get_attribute("aria-controls") == dialog.get_attribute("id") and dialog.get_attribute("id")
    assert not field.get_attribute("aria-activedescendant")
    role("textbox", "Notes").fill("Keep open")
    expect(dialog).to_be_visible()
    role("button", "Done").click()
    expect(dialog).to_have_count(0)
    expect(page.get_by_text("Open events: +-", exact=True)).to_be_visible()
    expect(page.get_by_text("Typed: Lucy", exact=True)).to_be_visible()
    role("button", "Open team").click()
    team = role("dialog", "Team actions")
    expect(team).to_be_focused()
    expect(role("combobox", "Team")).to_have_attribute("aria-expanded", "true")
    team.press("Escape")
    expect(team).to_have_count(0)
    expect(page.get_by_text("Search requests: 0", exact=True)).to_be_visible()
    role("button", "Open team").click()
    expect(team).to_be_visible()
    role("button", "Open person").click()
    expect(team).to_have_count(0)
    print("Typeahead and Tokenizer handle dialogs open with focus, own their controls, retain query, dismiss, and skip list searches.")

    if dialog.count():
        dialog.press("Escape")
        expect(dialog).to_have_count(0)
    role("button", "Switch role").click()
    field.fill("Ada")
    expect(role("option", "Ada")).to_be_visible()
    layer = role("listbox", "Person").evaluate_handle("el => el.parentElement")
    before = page.get_by_text("Open events:", exact=False).text_content()
    field.press("Enter")
    expect(dialog).to_be_focused()
    expect(role("option", "Ada")).to_have_count(0)
    assert dialog.evaluate("(el, layer) => el.parentElement === layer", layer)
    assert page.get_by_text("Open events:", exact=False).text_content() == before
    print("Picking a result switches to the dialog without a close or second open notification.")

    dialog.press("Escape")
    role("button", "Switch team role").click()
    field = role("combobox", "Team")
    field.fill("Ada")
    expect(role("option", "Ada")).to_be_visible()
    events = page.get_by_text("Team events:", exact=False)
    layer = role("listbox", "Team").evaluate_handle("el => el.parentElement")
    before = events.text_content()
    field.press("Enter")
    expect(team).to_be_focused()
    expect(events).to_have_text(before)
    assert team.evaluate("(el, layer) => el.parentElement === layer", layer)
    print("Tokenizer selection also keeps its open state across the role change.")

    if args.require_dialog_accessibility:
        team.press("Escape")
        opener = role("button", "Open person")
        opener.focus()
        expect(opener).to_be_focused()
        opener.press("Enter")
        expect(dialog).to_be_focused()
        popup_type = role("combobox", "Person").get_attribute("aria-haspopup")
        dialog.press("Escape")
        expect(dialog).to_have_count(0)
        returned = opener.evaluate("el => el.getRootNode().activeElement === el")
        assert (popup_type, returned) == ("dialog", True), (
            f"Expected a dialog popup and focus back on Open person, got {popup_type!r}, {returned}.")
