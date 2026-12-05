"""Exercise plugin identity and ordered transforms through the installed Table package."""
from playwright.sync_api import expect
from helpers.installed_sample import installed_sample

with installed_sample("tests/e2e/fixtures/TablePluginOrder.tsx") as page:
    table = page.get_by_role("table", name="Ordered plugins")
    headers = table.get_by_role("columnheader")
    expect(headers).to_have_text(["#", "Project", "Assigned reviewer"])
    expect(table.get_by_role("cell")).to_have_text(["1", "Design", "Ada"])
    expect(page.get_by_role("table", name="Native order").get_by_role("columnheader")).to_have_text(["#", "id"])
    reviewer = headers.last.element_handle()
    cell = table.get_by_role("cell", name="Ada").element_handle()
    page.get_by_role("button", name="Recreate record").click()
    expect(page.get_by_text("Second record", exact=True)).to_be_visible()
    page.evaluate("() => new Promise(done => requestAnimationFrame(() => requestAnimationFrame(done)))")
    assert table.get_by_role("cell", name="Ada").evaluate("(current, previous) => current === previous", cell)
    assert headers.last.evaluate("(current, previous) => current === previous", reviewer)
    reverse = page.get_by_role("button", name="Reverse custom plugins")
    reverse.click()
    expect(headers).to_have_text(["#", "Project", "Reviewer"])
    reverse.click()
    expect(headers).to_have_text(["#", "Project", "Assigned reviewer"])
    page.get_by_role("button", name="Insert row index between transforms").click()
    expect(headers).to_have_text(["#", "Project", "Indexed reviewer"])
    expect(table.get_by_role("cell", name="Ada")).to_be_visible()
    warnings = []
    page.on("console", lambda msg: warnings.append(msg.text) if 'Plugin "invalid"' in msg.text else None)
    diagnose = page.get_by_role("button", name="Check invalid plugin")
    diagnose.click()
    diagnose.click()
    expect(page.get_by_role("table", name="Native order").get_by_role("columnheader")).to_have_text(["#", "owner"])
    assert len(warnings) == 3, warnings
    assert all(any(term in warning for warning in warnings)
               for term in ["unknown key", "non-function value", "no transform methods"]), warnings
    print("Development warnings for invalid plugins were reported once.")
    print("Plugin identity, canonical slots, native ordering and sequential custom column transforms passed.")

for engine in ["chromium", "webkit"]:
    with installed_sample("tests/e2e/fixtures/TablePluginColumns.tsx", browser_name=engine) as page:
        for header in ["Original", "Replacement", "Indexed Replacement", "Empty", "Generated", "Original"]:
            for label in ["Root columns", "Subpath columns"]:
                expect(page.get_by_role("table", name=label).get_by_role("columnheader")).to_have_text([header])
            page.get_by_role("button", name="Next columns").click()
        page.get_by_role("button", name="Change header").click()
        expect(page.get_by_role("table", name="Reactive columns").get_by_role("columnheader")).to_have_text("Updated header")
        print(f"Root and subpath custom transforms kept original columns, metadata and array identity in {engine}.")
