"""Verify selection cancellation and consecutive picks from a settled focus list."""
import argparse
import re
from pathlib import Path
from playwright.sync_api import expect
from helpers.editor_sample import editor_sample
from helpers.installed_sample import installed_sample

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--browser", choices=["chromium", "webkit"], default="chromium")
parser.add_argument("--editor", action="store_true")
args = parser.parse_args()
fixture = Path(__file__).resolve().parents[1] / "fixtures/SearchSelection.tsx"
sample = (editor_sample(fixture.read_text(), args.browser, "typeahead") if args.editor
          else installed_sample(fixture, browser_name=args.browser, locale="en-US", package_modules=True))
with sample as page:
    first = page.get_by_role("combobox", name="First search")
    log = page.get_by_role("group", name=re.compile(r"^Trace: "))
    def events():
        return log.get_attribute("aria-label").removeprefix("Trace: ").split(" / ")
    first.fill("picked")
    option = page.get_by_role("option", name="Match picked")
    expect(option).to_be_visible()
    before = events()
    first.press("Enter")
    expect(log).to_have_attribute("aria-label", "Trace: " + " / ".join(before + ["cancel", "first selected", "first closed", "cancel"]))
    before = events()
    page.get_by_role("button", name="Disable first field").click()
    expect(first).to_be_disabled()
    expect(log).to_have_attribute("aria-label", "Trace: " + " / ".join(before + ["disable first", "cancel"]))

    trees = page.get_by_role("combobox", name="Trees")
    trees.focus()
    options = page.get_by_role("option")
    expect(options).to_have_text(["Maple", "Oak", "Pine"])
    before = events()
    page.get_by_role("option", name="Oak").click()
    expect(options).to_have_text(["Maple", "Pine"])
    pine = page.get_by_role("option", name="Pine")
    expect(trees).to_have_attribute("aria-activedescendant", pine.get_attribute("id"))
    trees.press("Enter")
    expect(options).to_have_text(["Maple"])
    maple = page.get_by_role("option", name="Maple")
    expect(trees).to_have_attribute("aria-activedescendant", maple.get_attribute("id"))
    trees.press("Enter")
    expect(options).to_have_count(0)
    expect(log).to_have_attribute("aria-label", "Trace: " + " / ".join(before + ["choose Oak", "cancel choices", "choose Pine", "cancel choices", "cancel choices", "choose Maple", "cancel choices", "cancel choices"]))
    external = page.get_by_role("button", name="Use external selection")
    external.focus()
    expect(external).to_be_focused()
    external.press("Space")
    trees.focus()
    expect(options).to_have_text(["Maple", "Oak", "Pine"])
    page.get_by_role("option", name="Oak").click()
    expect(trees).to_have_attribute("aria-expanded", "false")
    expect(options).to_have_count(0)
print("Selection and disabling cancel the source; consecutive focus-list picks retain the next option without refetching.")
