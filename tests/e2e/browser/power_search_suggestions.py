"""Check which typed values the public PowerSearch suggestion commits."""
import argparse
import json
from pathlib import Path
from playwright.sync_api import expect
from helpers.editor_sample import editor_sample
from helpers.installed_sample import installed_sample

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--editor", action="store_true")
parser.add_argument("--browser", choices=["chromium", "webkit"], default="chromium")
args = parser.parse_args()
fixture = Path(__file__).resolve().parents[1] / "fixtures/PowerSearchSuggestions.tsx"
sample = (editor_sample(fixture.read_text(), args.browser, "power-search") if args.editor else
          installed_sample(fixture, browser_name=args.browser, locale="en-US", package_modules=True))
with sample as page:
    def button(name):
        return page.get_by_role("button", name=name, exact=True)

    expect(page.get_by_text("Operator @astryx.powersearch.operator.notContains", exact=True)).to_be_visible()
    expect(page.get_by_text("Matches First,Second", exact=True)).to_be_visible()
    for sheet in (True, False):
        if not sheet:
            button("Use popover").click()
        for query, labels, index, saved in [
            ("  Red  ", ['"  Red  "'], 0, ["name", "contains", "  Red  "]),
            ("Color r", ['"Color r"', "Color is Red", "Color is Red rose"], 1, ["color", "is", "r1"]),
            ("Name contains   Ada  ", ['"Name contains   Ada  "', 'Name contains "  Ada  "'], 1, ["name", "contains", "  Ada  "]),
        ]:
            if sheet:
                button("Projects Filter projects").click()
                panel = page.get_by_role("dialog", name="Add filter")
                search = panel.get_by_label("Search", exact=True)
                rows = panel.get_by_role("list", name="Search results").get_by_role("button")
            else:
                search = page.get_by_role("combobox", name="Projects", exact=True)
                rows = page.get_by_role("listbox").get_by_role("option")
            search.fill(query)
            expect(rows).to_have_count(len(labels))
            assert rows.all_text_contents() == labels, (query, rows.all_text_contents())
            rows.nth(index).click()
            if sheet:
                page.get_by_role("dialog", name="Filters").get_by_role("button", name="Done").click()
            expected = "Saved " + json.dumps([saved], separators=(",", ":"))
            expect(page.get_by_text(expected, exact=True)).to_be_visible()
            assert page.get_by_text(expected, exact=True).text_content() == expected
            if saved[0] == "color":
                expect(page.get_by_text("Matches First", exact=True)).to_be_visible()
            button("Clear saved filters").click()
    print("Both presentations preserved the typed text and selected the first matching enum key.")
