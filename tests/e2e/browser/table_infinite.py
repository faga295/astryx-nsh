"""Incremental loading through the installed NSH Table and its real Web viewport."""
from playwright.sync_api import expect
from helpers.installed_sample import installed_sample


with installed_sample("docs/examples/table/infinite") as page:
    button = lambda label: page.get_by_role("button", name=label, exact=True)
    load = button("Load more")
    table = page.get_by_role("table", name="Batches")
    expect(page.get_by_text("Requests 1", exact=True)).to_be_visible()
    expect(load).to_have_attribute("aria-busy", "true")
    status = load.locator('[role="status"][aria-live="polite"]')
    expect(status).to_have_count(1)
    expect(status).to_have_text("Loading")
    expect(load.get_by_role("progressbar")).to_have_count(0)
    expect(table.get_by_role("button", name="Load more")).to_have_count(0)
    expect(page.get_by_text("No data", exact=True)).to_have_count(0)
    load.focus()
    page.keyboard.press("Enter")
    expect(page.get_by_text("Requests 1", exact=True)).to_be_visible()

    button("Reject batch").click()
    expect(status).to_have_text("")
    original_status = status.element_handle()
    status.evaluate("""region => {
      window.messages = [];
      let value = region.textContent;
      new MutationObserver(() => {
        if (region.textContent !== value) {
          value = region.textContent;
          window.messages.push(value);
        }
      }).observe(region, {characterData:true, childList:true, subtree:true});
    }""")
    expect(page.get_by_text("No data", exact=True)).to_be_visible()
    load.focus()
    page.keyboard.press("Space")
    expect(page.get_by_text("Requests 2", exact=True)).to_be_visible()
    expect(load).to_be_focused()
    button("Toggle external loading").click()
    button("Resolve batch").click()
    expect(table.get_by_text("Batch 2", exact=True)).to_be_visible()
    expect(load).to_have_attribute("aria-busy", "true")
    expect(page.get_by_text("Requests 2", exact=True)).to_be_visible()
    expect(status).to_have_text("Loading")
    assert status.evaluate("(node, original) => node === original", original_status)
    assert page.evaluate("window.messages") == ["Loading"]
    button("Toggle external loading").click()
    expect(page.get_by_text("Requests 3", exact=True)).to_be_visible()

    region = page.get_by_role("group", name="Batches")
    left = load.bounding_box()["x"]
    region.evaluate("e => { e.scrollLeft = 250; e.dispatchEvent(new Event('scroll')); }")
    page.wait_for_function("document.querySelector('[role=group][aria-label=Batches]').scrollLeft > 200")
    expect(load).to_be_in_viewport()
    assert abs(load.bounding_box()["x"] - left) < 3
    button("Reject batch").click()
    button("Make next batch the last").click()
    load.focus()
    page.keyboard.press("Enter")
    expect(table.get_by_text("Final batch", exact=True)).to_be_visible()
    expect(load).to_have_count(0)
    expect(region).to_be_focused()
    expect(table.get_by_text("Batch 2", exact=True)).to_be_visible()
    print("Web automatic first load, retry, settlement gate, pinned command and exhaustion focus passed")

with installed_sample("docs/examples/table/infinite") as page:
    button = lambda label: page.get_by_role("button", name=label, exact=True)
    expect(page.get_by_text("Requests 1", exact=True)).to_be_visible()
    button("Show history").click()
    table = page.get_by_role("table", name="Batches")
    expect(table.get_by_text("History 1", exact=True)).to_be_visible()
    button("Resolve batch").click()
    block = page.locator('[data-testid$="-viewport"]')
    expect(block).to_have_count(1)
    assert block.evaluate("e => e.scrollHeight > 10 * e.clientHeight")
    expect(table.get_by_text("History 60", exact=True)).to_have_count(0)
    page.wait_for_timeout(180)
    expect(page.get_by_text("Requests 1", exact=True)).to_be_visible()
    block.evaluate("e => { e.scrollTop = e.scrollHeight; e.dispatchEvent(new Event('scroll')); }")
    expect(table.get_by_text("History 60", exact=True)).to_be_visible()
    expect(page.get_by_text("Requests 2", exact=True)).to_be_visible()
    expect(table.get_by_role("button", name="Load more")).to_have_count(0)
    print("Windowed rows and load command share the block viewport; offscreen sentinel waits until the end")

with installed_sample("docs/examples/table/infinite") as page:
    button = lambda label: page.get_by_role("button", name=label, exact=True)
    load = button("Load more")
    expect(page.get_by_text("Requests 1", exact=True)).to_be_visible()
    page.evaluate("window.IntersectionObserver = undefined")
    button("Resolve batch").click()
    expect(page.get_by_text("Batch 1", exact=True)).to_be_visible()
    expect(load).not_to_have_attribute("aria-busy", "true")
    load.focus()
    page.keyboard.press("Enter")
    expect(page.get_by_text("Requests 2", exact=True)).to_be_visible()
    button("Finish").focus()
    page.keyboard.press("Enter")
    expect(load).to_have_count(0)
    expect(button("Finish")).to_be_focused()
    print("Missing observer keeps manual loading available; exhaustion preserves unrelated focus")

with installed_sample("tests/e2e/fixtures/TableFirstBatch.tsx") as page:
    page.evaluate("window.IntersectionObserver = undefined")
    page.get_by_role("button", name="Enable loading").click()
    expect(page.get_by_text("Waiting for rows", exact=True)).to_be_visible()
    load = page.get_by_role("button", name="Load more", exact=True)
    load.focus()
    expect(load).to_be_focused()
    before = load.element_handle()
    page.keyboard.press("Enter")
    expect(page.get_by_text("First row", exact=True)).to_be_visible()
    assert load.evaluate("(element, before) => element === before", before)
    expect(load).to_be_focused()
    print("First batch keeps the same focused command as the empty table begins windowing rows")

with installed_sample("tests/e2e/fixtures/TableFirstBatch.tsx") as page:
    page.get_by_role("button", name="Enable loading").click()
    expect(page.get_by_text("Third row", exact=True)).to_be_visible()
    expect(page.get_by_role("button", name="Load more", exact=True)).to_have_count(0)
    print("Three immediate short batches rearm without another scroll gesture")
