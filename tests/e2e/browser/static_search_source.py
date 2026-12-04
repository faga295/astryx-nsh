"""The package search factory preserves selection data through Tokenizer."""
import argparse
from pathlib import Path
from playwright.sync_api import expect
from helpers.editor_sample import editor_sample
from helpers.installed_sample import installed_sample

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--browser", choices=["chromium", "webkit"], default="chromium")
parser.add_argument("--editor", action="store_true")
args = parser.parse_args()
fixture = Path(__file__).resolve().parents[1] / "fixtures/StaticSearchSource.tsx"
sample = (editor_sample(fixture.read_text(), args.browser, "typeahead") if args.editor
          else installed_sample(fixture, browser_name=args.browser, package_modules=True))
with sample as page:
    expect(page.get_by_text("Static source ready")).to_be_visible()
    field = page.get_by_role("combobox", name="Member")
    field.fill("engi")
    option = page.get_by_role("option", name="Sam")
    expect(option).to_be_visible()
    expect(page.get_by_role("option")).to_have_count(1)
    option.click()
    expect(page.get_by_text("add Engineer", exact=True)).to_be_visible()
    expect(page.get_by_text("Selected Engineer", exact=True)).to_be_visible()
    field.press("Backspace")
    expect(page.get_by_text("remove Engineer", exact=True)).to_be_visible()
    page.get_by_role("combobox", name="Owner").fill("analyst")
    page.get_by_role("group", name="Member matches").get_by_role("option", name="Ada").click()
    expect(page.get_by_text("Owner alias: Analyst")).to_be_visible()
print("Static search, source identity and typed Tokenizer add/remove passed.")
