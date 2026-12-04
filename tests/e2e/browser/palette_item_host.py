"""Read the installed option's accessible name, native ref and mouse entry."""
import argparse
import re
from playwright.sync_api import expect
from helpers.installed_sample import installed_sample

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--browser", choices=["chromium", "webkit"], default="chromium")
parser.add_argument("--require-dom-attributes", action="store_true")
args = parser.parse_args()

with installed_sample("tests/e2e/fixtures/PaletteItemHost.tsx", browser_name=args.browser, locale="en-US") as page:
    def button(name):
        return page.get_by_role("button", name=name, exact=True)

    option = page.get_by_test_id("settings-option")
    expect(page.get_by_role("option", name="Via ARIA", exact=True)).to_have_text("Alias content")
    expect(option).to_have_role("option")
    expect(option).to_have_accessible_name("Open settings")
    expect(option).to_have_css("cursor", "pointer")
    owner = page.get_by_test_id("option-owner")
    def check_ref():
        expect(owner).to_have_attribute("aria-controls", re.compile(r".+"))
        assert owner.evaluate("(e, row) => e.getRootNode().getElementById(e.getAttribute('aria-controls')) === row", option.element_handle())
    check_ref()
    original = option.element_handle()
    option.get_by_text("Settings icon").hover(modifiers=["Shift"])
    expect(page.get_by_text("Pointer mouse mouseenter true true true true", exact=True)).to_be_visible()
    box = option.bounding_box()
    assert (box["width"], box["height"]) == (190, 42), box
    button("Measure option").click()
    expect(page.get_by_text("Measured 190x42", exact=True)).to_be_visible()
    button("Toggle disabled").click()
    expect(option).to_be_disabled()
    expect(option).to_have_css("cursor", "default")
    option.click(force=True)
    expect(page.get_by_text("Chosen none", exact=True)).to_be_visible()
    button("Toggle disabled").click()
    expect(option).to_be_enabled()
    button("Rename option").click()
    expect(option).to_have_accessible_name("Preferences")
    button("Rename option").click()
    expect(option).to_have_accessible_name("Settings icon")
    assert option.evaluate("(el, old) => el === old", original)
    option.click()
    expect(page.get_by_text("Chosen settings", exact=True)).to_be_visible()
    other = page.get_by_role("option", name="Back to files")
    other.click()
    expect(page.get_by_text("Chosen back", exact=True)).to_be_visible()
    button("Toggle option").click()
    expect(option).to_have_count(0)
    assert owner.get_attribute("aria-controls") is None
    button("Measure option").click()
    expect(page.get_by_text("Measured unmounted", exact=True)).to_be_visible()
    button("Toggle option").click()
    expect(option).to_have_accessible_name("Settings icon")
    button("Measure option").click()
    expect(page.get_by_text("Measured 190x42", exact=True)).to_be_visible()
    check_ref()
    print("Option label overrides and fallback, pointer selection, mounted ref geometry and remount passed.")
    if args.require_dom_attributes:
        alias = page.get_by_role("option").filter(has_text="Alias content")
        expected = {"aria-label": "Via ARIA", "id": "standalone-alias", "data-kind": "command"}
        gaps = {key: alias.get_attribute(key) for key, value in expected.items() if alias.get_attribute(key) != value}
        assert not gaps, f"Standalone option DOM attribute differences: {gaps}"
