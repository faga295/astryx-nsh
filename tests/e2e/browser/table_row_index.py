"""Check the public row index plugin in installed packages and mounted tables."""
import argparse
from playwright.sync_api import expect
from helpers.installed_sample import installed_sample

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--browser", choices=["chromium", "webkit"], default="chromium")
args = parser.parse_args()
with installed_sample("tests/e2e/fixtures/TableRowIndexPlugin.tsx", browser_name=args.browser) as page:
    expect(page.get_by_text("43", exact=True)).to_be_visible()
    expect(page.get_by_role("group", name="Duplicate reference").get_by_text("3", exact=True)).to_be_visible()
    expect(page.get_by_role("table", name="Precomputed columns").get_by_role("cell")).to_have_text(["3", "Alpha", "2", "Beta"])
    for label in ["Native ordinal", "Installed ordinal", "Root factory"]:
        cells = page.get_by_role("table", name=label).get_by_role("cell")
        expect(cells).to_have_text(["1", "Alpha", "2", "Beta", "3", "Gamma"])
    page.get_by_role("button", name="Reorder projects").click()
    for label in ["Native ordinal", "Installed ordinal", "Root factory"]:
        cells = page.get_by_role("table", name=label).get_by_role("cell")
        expect(cells).to_have_text(["1", "Gamma", "2", "Beta", "3", "Alpha"])
    page.get_by_role("button", name="Read mounted ordinal").click()
    expect(page.get_by_role("group", name="Mounted number").get_by_text("3", exact=True)).to_be_visible()
    window = page.get_by_role("table", name="Windowed ordinal")
    expect(window.get_by_role("cell", name="Entry 0", exact=True)).to_be_visible()
    expect(window.get_by_role("row").nth(1).get_by_role("cell")).to_have_text(["1", "Entry 0"])
    assert window.get_by_role("row").count() < 160
    print("Direct transforms, retained columns, reference lookup, mounted ordinals and windowing passed in " + args.browser)

with installed_sample("tests/e2e/fixtures/TableRowIndexReference.tsx", browser_name=args.browser) as page:
    steps = [("1", "2"), ("2", "1"), ("", ""), ("2", "1"), ("2", "2"), ("", ""), ("1", "2"), ("1", "2")]
    for step, (alpha, beta) in enumerate(steps):
        if step:
            page.get_by_role("button", name="Change reference").click()
        for label in ["Root reference", "Subpath reference", "Transformed reference"]:
            cells = page.get_by_role("table", name=label).get_by_role("cell")
            expected = ["", "Alpha", "", "Beta"] if step == 6 and label == "Transformed reference" else [alpha, "Alpha", beta, "Beta"]
            expect(cells).to_have_text(expected)
    window = page.get_by_role("table", name="Window reference")
    expect(window.get_by_role("cell", name="Entry 0", exact=True)).to_have_count(1)
    assert window.get_by_role("row").count() < 81
    page.get_by_role("button", name="Change numbering").click()
    for label in ["Root reference", "Subpath reference", "Transformed reference"]:
        table = page.get_by_role("table", name=label)
        expect(table.get_by_role("columnheader").first).to_have_text("Rank")
        expect(table.get_by_role("cell")).to_have_text(["10", "Alpha", "11", "Beta"])
    expect(window.get_by_role("row")).to_have_count(81)
    expect(window.get_by_role("row").nth(1).get_by_role("cell")).to_have_text(["10", "Entry 0"])
    page.get_by_role("button", name="Change numbering").click()
    expect(window.get_by_role("cell", name="Entry 79", exact=True)).to_have_count(0)
    expect(window.get_by_role("row").nth(1).get_by_role("cell")).to_have_text(["1", "Entry 0"])
    print("Live label, offset, and switching row windowing off and on passed in " + args.browser)
    print("Live reference order, object identity, key replacement and return to position numbering passed in " + args.browser)
