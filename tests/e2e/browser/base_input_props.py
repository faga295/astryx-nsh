"""Check BaseTypeahead style precedence and focusable read-only fields on the actual input."""
import argparse
from pathlib import Path
from playwright.sync_api import expect
from helpers.editor_sample import editor_sample
from helpers.installed_sample import installed_sample

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--browser", choices=["chromium", "webkit"], default="chromium")
parser.add_argument("--editor", action="store_true")
args = parser.parse_args()
fixture = Path(__file__).resolve().parents[1] / "fixtures/BaseInputProps.tsx"
sample = (editor_sample(fixture.read_text(), args.browser, "typeahead") if args.editor
          else installed_sample(fixture, browser_name=args.browser, package_modules=True))
with sample as page:
    field = page.get_by_role("combobox", name="Member", exact=True)
    other = page.get_by_role("combobox", name="Other member")
    # The platform scales input fonts. Compare against the second input's configured 16.
    expect(other).to_be_visible()
    expect(other).to_have_css("width", "220px")
    unit = other.evaluate("e => parseFloat(getComputedStyle(e).fontSize) / 16")
    expect(field).to_have_css("font-size", f"{28 * unit:g}px")
    expect(field).to_have_css("color", "rgb(138, 32, 64)")
    expect(field).to_have_css("width", "210px")
    expect(field).to_have_css("letter-spacing", "2px")
    before = page.get_by_role("textbox", name="Before member")
    before.focus()
    before.press("Tab")
    expect(field).to_be_focused()
    expect(page.get_by_text("Member has focus", exact=True)).to_be_visible()
    expect(field).to_be_disabled()
    expect(field).to_have_attribute("readonly", "")
    field.press("a")
    expect(field).to_have_value("")
    page.get_by_text("Remove inline style", exact=True).hover()
    expect(field).to_have_css("font-size", f"{22 * unit:g}px")
    expect(field).to_have_css("color", "rgb(36, 104, 172)")
    expect(field).to_have_css("width", "190px")
    expect(field).to_have_css("letter-spacing", "2px")
    expect(field).to_be_focused()
    field.press("Enter")
    expect(page.get_by_text("Chosen Ada", exact=True)).to_be_visible()
    before.focus()
    page.get_by_role("button", name="Focus member", exact=True).click()
    expect(field).to_be_focused()
    expect(page.get_by_text("Member has focus", exact=True)).to_be_visible()
    field.press("Escape")
    page.get_by_role("button", name="Toggle read-only").click()
    field.fill("ad")
    expect(field).to_have_value("ad")
    expect(page.get_by_role("option", name="Ada", exact=True)).to_be_visible()
print("Input styles, reactive precedence, keyboard focus, read-only editing and selection passed.")
