"""Run the installed package's filter conversion contract on the Web host."""
import argparse

from playwright.sync_api import expect
from helpers.installed_sample import installed_sample

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--browser", choices=["chromium", "webkit"], default="chromium")
args = parser.parse_args()
with installed_sample("tests/e2e/fixtures/TableSearchFilters.tsx", browser_name=args.browser) as page:
    expect(page.get_by_text("Table filter conversion passed", exact=True)).to_be_visible()
    print(f"Installed root and Table filter conversion passed in {args.browser}.")
