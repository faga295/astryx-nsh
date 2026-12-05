"""A raw-root TableContext reader keeps descendant state while appearance changes."""
import argparse
from playwright.sync_api import expect
from helpers.installed_sample import installed_sample

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--browser", choices=["chromium", "webkit"], default="chromium")
parser.add_argument("--require-react-state", action="store_true",
                    help="also require state retention for eager reads and provider clearing")
args = parser.parse_args()
with installed_sample("tests/e2e/fixtures/TableContextReader.tsx", browser_name=args.browser) as page:
    def click(label):
        page.get_by_role("button", name=label, exact=True).click()

    def visible(text):
        expect(page.get_by_text(text, exact=True)).to_be_visible()

    fields = "dividers,hasHover,isStriped,textOverflow,verticalAlign"
    visible("Snapshot compact " + fields)
    gaps = []
    click("Eager count 0")
    click("Count 0")
    counter = page.get_by_role("button", name="Count 1", exact=True).element_handle()
    click("Toggle density")
    visible("Density spacious")
    visible("Snapshot spacious " + fields)
    button = page.get_by_role("button", name="Count 1", exact=True)
    expect(button).to_be_visible()
    assert button.evaluate("(current, previous) => current === previous", counter)
    visible("Eager spacious")
    if page.get_by_role("button", name="Eager count 1", exact=True).count() == 0:
        gaps.append("eager field read reset the counter on density change")
    click("Toggle provider")
    visible("Outside table")
    visible("Null snapshot")
    if page.get_by_role("button", name="Count 1", exact=True).count() == 0:
        gaps.append("provider clearing reset the counter despite identical returned component type")
    click("Toggle provider")
    visible("Density spacious")
    click("Replace reader")
    visible("Replacement spacious")
    click("Toggle density")
    visible("Replacement compact")
    if args.require_react_state:
        assert not gaps, gaps
    print("Root reader preserved the same mounted counter, updated eager and live fields, passed null and replaced its callback in " + args.browser)
