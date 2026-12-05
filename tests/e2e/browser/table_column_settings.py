"""Check direct column transforms and installed tables using the same controlled keys."""
import argparse

from playwright.sync_api import expect
from helpers.installed_sample import installed_sample

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--browser", choices=["chromium", "webkit"], default="chromium")
args = parser.parse_args()
with installed_sample("tests/e2e/fixtures/TableColumnSettings.tsx", browser_name=args.browser) as page:
    expect(page.get_by_text("Shared column settings", exact=True)).to_be_visible()
    toggle = page.get_by_role("button", name="Change columns")
    for i, (headers, direct) in enumerate([
        (["Owner", "Project"], "Owner, Second owner, Project"),
        (["Project"], "Project"),
        (["Owner", "Project"], "Owner, Second owner, Project"),
    ]):
        if i:
            toggle.click()
        expect(page.get_by_text("Direct columns " + direct, exact=True)).to_be_visible()
        for name in ["Column settings", "Root column settings"]:
            table = page.get_by_role("table", name=name, exact=True)
            expect(table.get_by_role("columnheader")).to_have_text(headers)
    root = page.get_by_role("table", name="Root column settings", exact=True)
    columns = root.get_by_role("columnheader")
    original_header = columns.first.element_handle()
    page.get_by_role("button", name="Reapply same keys").click()
    page.evaluate("() => new Promise(done => requestAnimationFrame(() => requestAnimationFrame(done)))")
    assert columns.first.evaluate("(header, before) => header === before", original_header)
    swap = page.get_by_role("button", name="Swap root plugin")
    mount = page.get_by_role("button", name="Mount root table")
    swap.click()
    expect(columns).to_have_text(["Owner"])
    toggle.click()
    expect(page.get_by_text("Direct columns Project", exact=True)).to_be_visible()
    expect(columns).to_have_text(["Owner"])
    swap.click()
    expect(columns).to_have_text(["Project"])
    mount.click()
    expect(root).to_have_count(0)
    toggle.click()
    mount.click()
    expect(columns).to_have_text(["Owner", "Project"])
    override = page.get_by_role("button", name="Override transform")
    override.click()
    for name in ["Column settings", "Root column settings"]:
        expect(page.get_by_role("table", name=name, exact=True).get_by_role("columnheader")).to_have_text(["Custom owner"])
    override.click()
    expect(columns).to_have_text(["Owner", "Project"])
    print("Plugin replacement, unmount, remount and caller-overridden transform passed.")
    print("Direct column identity, detached transform, controlled ordering and both table entries passed in " + args.browser)

with installed_sample("tests/e2e/fixtures/TableColumnSettingsState.tsx", browser_name=args.browser) as page:
    headers = page.get_by_role("table", name="Controlled columns").get_by_role("columnheader")
    expect(headers).to_have_text(["Project", "Owner"])
    page.get_by_role("button", name="Toggle owner").click()
    expect(headers).to_have_text(["Project"])
    expect(page.get_by_text("Active id", exact=True)).to_be_visible()
    page.get_by_role("button", name="Change config").click()
    expect(headers).to_have_text(["Owner"])
    expect(page.get_by_text("Owner required", exact=True)).to_be_visible()
    page.get_by_role("button", name="Toggle owner").click()
    expect(page.get_by_text("Callback initial", exact=True)).to_be_visible()
    page.get_by_role("button", name="Apply empty selection").click()
    expect(page.get_by_text("Callback replacement", exact=True)).to_be_visible()
    expect(headers).to_have_text(["Project", "Owner"])
    print("Controlled state operations, required keys, callback replacement and both package entries passed in " + args.browser)
