"""Verify ownership of an installed palette field's popup and its accessible name."""
import argparse
import re
from playwright.sync_api import expect
from helpers.installed_sample import installed_sample

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--browser", choices=["chromium", "webkit"], default="chromium")
parser.add_argument("--require-all-field-attributes", action="store_true")
args = parser.parse_args()

with installed_sample("tests/e2e/fixtures/PalettePopup.tsx", browser_name=args.browser, locale="en-US") as page:
    field = lambda name: page.get_by_role("combobox", name=name, exact=True)
    finder = field("File finder")
    expect(finder).to_be_visible()
    native = field("Native popup")
    expect(native).to_have_attribute("aria-expanded", "false")
    expect(native).to_have_attribute("aria-haspopup", "listbox")
    original = finder.element_handle()
    assert finder.evaluate("e => e.tagName") == "INPUT"
    assert finder.get_attribute("aria-expanded") is None
    toggle = page.get_by_role("button", name="Toggle caller popup")
    toggle.click()
    expect(finder).to_have_attribute("aria-expanded", "true")
    expect(native).to_have_attribute("aria-expanded", "true")
    toggle.click()
    expect(finder).not_to_have_attribute("aria-expanded", "true")
    assert finder.get_attribute("aria-expanded") is None
    assert finder.evaluate("(e, previous) => e === previous", original)
    closed = field("Explicit closed")
    expect(closed).to_have_attribute("aria-expanded", "false")
    expect(closed).to_have_attribute("aria-haspopup", "listbox")
    for name in ["Controls only", "Owns only", "Explicit combo", "Dialog trigger"]:
        expect(field(name)).to_have_attribute("aria-expanded", "true")
    for name in ["Plain field", "Explicit text"]:
        expect(field(name)).to_have_count(0)
        expect(page.locator("input").and_(page.get_by_label(name, exact=True))).to_be_visible()
    palette = field("Palette field")
    expect(palette).to_have_attribute("aria-expanded", "true")
    option = page.get_by_role("option", name="Read file")
    expect(option).to_be_visible()
    palette.focus()
    palette.press("ArrowDown")
    expect(option).to_have_attribute("id", re.compile(r".+"))
    expect(palette).to_have_attribute("aria-activedescendant", option.get_attribute("id"))
    assert palette.evaluate("e => e.getRootNode().getElementById(e.getAttribute('aria-controls'))?.getAttribute('role')") == "listbox"
    assert palette.get_attribute("aria-controls") != "files"
    print("Standalone popup ownership, omitted and false expansion, real input identity, names and palette precedence passed.")
    if args.require_all_field_attributes:
        expected = [(closed, "aria-autocomplete", "both"), (closed, "aria-controls", "files"),
                    (closed, "aria-activedescendant", "read"), (field("Owns only"), "aria-owns", "files"),
                    (field("Controls only"), "aria-autocomplete", "list"),
                    (field("Dialog trigger"), "aria-haspopup", "dialog"),
                    (page.locator("input").and_(page.get_by_label("Plain field", exact=True)), "role", "searchbox")]
        gaps = [(prop, want, el.get_attribute(prop)) for el, prop, want in expected if el.get_attribute(prop) != want]
        assert not gaps, f"Unaligned field attributes (attribute, expected, actual): {gaps}"
