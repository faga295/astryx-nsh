"""Exercise controlled detail panels through the installed Table component."""
import argparse

from playwright.sync_api import expect

from helpers.installed_sample import installed_sample


parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--require-panel-column-span", action="store_true",
                    help="also require the full-width detail cell to expose its logical column span")
args = parser.parse_args()

with installed_sample("docs/examples/table/row-expansion") as page:
    table = page.get_by_role("table", name="Projects")
    button = lambda name: page.get_by_role("button", name=name, exact=True)
    design = table.get_by_text("Design", exact=True)
    toggle = button("Expand Design")
    expect(table.get_by_role("columnheader", name="Row expansion")).to_be_visible()
    expect(button("Expand Archive")).to_have_count(0)
    expect(table.get_by_text("Owner: Bea")).to_have_count(0)
    design.click()
    expect(toggle).to_have_attribute("aria-expanded", "false")
    toggle.focus()
    original = toggle.element_handle()
    row = table.get_by_role("row").filter(has=page.get_by_text("Design", exact=True))
    original_row = row.element_handle()
    review = button("Review Docs").element_handle()
    docs_row = table.get_by_role("row").filter(has=page.get_by_text("Docs", exact=True))
    stripe = docs_row.evaluate("e => getComputedStyle(e).backgroundColor")
    before = table.get_by_role("row").count()
    page.keyboard.press("Enter")
    opened = button("Collapse Design")
    expect(opened).to_be_focused()
    expect(opened).to_have_attribute("aria-expanded", "true")
    assert opened.evaluate("(node, old) => node === old", original)
    assert row.evaluate("(node, old) => node === old", original_row)
    expect(table.get_by_role("row")).to_have_count(before + 1)
    panel = table.get_by_role("cell").filter(has_text="Owner: Ada")
    expect(panel).to_be_visible()
    logical_columns = table.get_by_role("columnheader").count()
    exposed_span = panel.evaluate("e => Number(e.getAttribute('aria-colspan') || e.colSpan || 1)")
    assert abs(panel.bounding_box()["width"] - row.bounding_box()["width"]) < 1
    assert row.bounding_box()["y"] < panel.bounding_box()["y"] < table.get_by_text("Docs", exact=True).bounding_box()["y"]
    assert docs_row.evaluate("e => getComputedStyle(e).backgroundColor") == stripe
    assert panel.evaluate("e => getComputedStyle(e).backgroundColor") == "rgba(0, 0, 0, 0)"
    def check_indent():
        actual = table.get_by_text("Owner: Ada", exact=True).bounding_box()["x"]
        assert abs(actual - design.bounding_box()["x"]) < 1
    check_indent()
    page.keyboard.press("Space")
    expect(toggle).to_be_focused()
    expect(panel).to_have_count(0)
    assert button("Review Docs").evaluate("(node, old) => node === old", review)

    design.click(button="right")
    menu_item = page.get_by_role("menuitem", name="Expand row")
    expect(menu_item).to_be_visible()
    menu_item.click()
    expect(opened).to_be_visible()
    design.click(button="right")
    page.get_by_role("menuitem", name="Collapse row").click()
    expect(toggle).to_be_visible()

    button("Toggle row clicks").click()
    design.click()
    expect(opened).to_be_visible()
    button("Review Design").click()
    expect(page.get_by_text("Reviews: 1")).to_be_visible()
    expect(opened).to_be_visible()
    bounds = design.bounding_box()
    y = bounds["y"] + bounds["height"] / 2
    page.mouse.move(bounds["x"] + 1, y)
    page.mouse.down()
    page.mouse.move(bounds["x"] + bounds["width"] - 1, y, steps=12)
    page.mouse.up()
    assert design.evaluate("el => el.ownerDocument.getSelection().toString().trim()")
    expect(opened).to_be_visible()

    button("Expand row").click()
    expect(table.get_by_text("Owner: Lin")).to_be_visible()
    button("Toggle Docs access").click()
    expect(table.get_by_text("Owner: Lin")).to_have_count(0)
    expect(button("Collapse row")).to_have_count(0)
    button("Toggle Docs access").click()
    expect(table.get_by_text("Owner: Lin")).to_be_visible()
    button("Toggle spacious style").click()
    check_indent()
    assert panel.evaluate("e => getComputedStyle(e).backgroundColor") != "rgba(0, 0, 0, 0)"
    button("Refresh projects").click()
    refreshed = table.get_by_text("Owner: Kim", exact=True)
    expect(refreshed).to_be_visible()
    expect(panel).to_have_count(0)
    expect(table.get_by_text("Owner: Lin", exact=True)).to_be_visible()
    assert refreshed.bounding_box()["y"] > design.bounding_box()["y"] > docs_row.bounding_box()["y"]
    button("Collapse all").click()
    expect(refreshed).to_have_count(0)
    expect(table.get_by_text("Owner: Lin")).to_have_count(0)
    expect(panel).to_have_count(0)
    print("Controlled panels, retained row and focus, context actions, text selection, nested commands and eligibility passed.")

with installed_sample("tests/e2e/fixtures/TableDetailRows.tsx") as page:
    table = page.get_by_role("table", name="Windowed projects")
    expect(table.get_by_text("Details of Project 23", exact=True)).to_have_count(1)
    expect(table.get_by_role("row")).to_have_count(26)
    expect(page.get_by_text("Requests 0", exact=True)).to_be_visible()
    expect(page.get_by_role("button", name="Load more")).to_have_count(0)
    # The caller can decline a toggle by keeping the supplied keys.
    table.get_by_role("button", name="Expand row").first.click()
    expect(table.get_by_role("row")).to_have_count(26)
    expect(table.get_by_text("Details of Project 0", exact=True)).to_have_count(0)
    page.get_by_role("button", name="Use flat rows").click()
    expect(table.get_by_text("Project 23", exact=True)).to_have_count(0)
    block = page.locator('[data-testid$="-viewport"]')
    block.evaluate("e => { e.scrollTop = e.scrollHeight; e.dispatchEvent(new Event('scroll')); }")
    expect(page.get_by_text("Requests 1", exact=True)).to_be_visible()
    print("Controlled detail keys, variable-height rows and return to flat virtualized loading passed.")

if args.require_panel_column_span:
    assert exposed_span == logical_columns, (
        f"Detail cell must expose {logical_columns} columns, found {exposed_span}.")
