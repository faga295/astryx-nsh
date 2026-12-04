"""Verify nearest-table appearance through native slots and layer boundaries."""
from playwright.sync_api import expect

from helpers.installed_sample import installed_sample

with installed_sample("docs/examples/table/context") as page:
    def shows(value):
        expect(page.get_by_text(value, exact=True)).to_be_visible()

    shows("Outside: none")
    shows("Provided: compact / none / false / true / bottom / truncate")
    shows("Cleared: none")
    shows("Cell: compact / grid / true / true / top / wrap")
    shows("Windowed: balanced / rows / false / false / middle / truncate")
    nested = "Nested: balanced / rows / false / false / middle / truncate"
    shows(nested)
    page.get_by_role("button", name="Count 0").click()
    shows("Snapshot: compact / 6")
    page.get_by_role("button", name="Change density").click()
    shows("Snapshot: spacious / 6")
    shows("Counter density: spacious")
    expect(page.get_by_role("button", name="Count 1")).to_be_visible()
    shows("Provided: none")
    shows("Cell: spacious / grid / true / true / top / wrap")
    shows(nested)
    page.get_by_role("button", name="Change density").click()
    shows("Provided: compact / none / false / true / bottom / truncate")
    expect(page.get_by_role("button", name="Count 1")).to_be_visible()
    page.get_by_role("button", name="Change density").click()
    page.get_by_role("button", name="Show dialog").click()
    shows("Dialog: none")
    page.get_by_role("button", name="Close dialog").click()
    page.get_by_role("button", name="Show popup").click()
    shows("Popup: none")
    shows("Anchor: spacious / grid / true / true / top / wrap")
    print("Table context updates, nested table, explicit provider and layer resets passed.")
