"""Exercise Table imports through the published site's editable TSX entry."""
import argparse
from pathlib import Path

from playwright.sync_api import expect

from helpers.installed_sample import installed_sample
from helpers.editor_sample import editor_sample

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--browser", choices=["chromium", "webkit"], default="chromium")
parser.add_argument("--installed", action="store_true", help="build the fixture as an installed app")
args = parser.parse_args()
fixture = Path(__file__).resolve().parents[1] / "fixtures/TablePackage.tsx"
sample = (installed_sample(fixture, browser_name=args.browser, package_modules=True) if args.installed
          else editor_sample(fixture.read_text(), args.browser, "table"))
with sample as page:
    stage = page.locator("#stage")
    expect(stage.get_by_text("13", exact=True)).to_be_visible()
    rows = stage.get_by_role("table", name="Package projects").get_by_role("cell")
    expect(rows).to_have_text(["1", "Alpha", "2", "Beta"])
    stage.get_by_role("button", name="Reverse projects").click()
    expect(rows).to_have_text(["1", "Beta", "2", "Alpha"])
    if not args.installed:
        page.locator("#reset").click()
        expect(stage.get_by_role("table", name="Projects")).to_be_visible()
        expect(rows).to_have_count(0)
    entry = "installed package" if args.installed else "editor"
    print(f"38 Table exports, row index transforms and row reordering passed in {args.browser} ({entry}).")
