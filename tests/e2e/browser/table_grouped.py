"""Group headers in the installed NSH table, including their horizontal geometry."""
from playwright.sync_api import expect
from helpers.installed_sample import installed_sample

with installed_sample("docs/examples/table/grouped") as page:
    table = page.get_by_role("table", name="Teams")
    groups = table.get_by_role("row")
    def toggle(name):
        return table.get_by_role("button", name=name, exact=True)
    core = toggle("Collapse group Core")
    expect(core).to_be_visible()
    expect(groups.nth(1)).to_contain_text("Infra")
    expect(groups.nth(2)).to_contain_text("Lin")
    heading_row = groups.nth(3)
    heading_cell = heading_row.get_by_role("cell")
    expect(heading_cell).to_have_count(1)
    assert abs(heading_cell.bounding_box()["width"] - heading_row.bounding_box()["width"]) < 2
    expect(groups.nth(3)).to_contain_text("(2)")
    assert groups.nth(3).get_attribute("aria-expanded") is None
    expect(core).to_have_attribute("aria-expanded", "true")
    core.focus()
    page.keyboard.press("Enter")
    closed = toggle("Expand group Core")
    expect(closed).to_be_focused()
    expect(closed).to_have_attribute("aria-expanded", "false")
    expect(table.get_by_text("Ada", exact=True)).to_have_count(0)
    page.keyboard.press("Space")
    expect(core).to_be_focused()
    expect(table.get_by_text("Ada", exact=True)).to_be_visible()
    page.keyboard.press("Enter")
    expect(closed).to_be_focused()
    page.get_by_role("button", name="Add member").click()
    expect(groups.nth(3)).to_contain_text("(3)")
    expect(table.get_by_text("Bea", exact=True)).to_have_count(0)
    groups.nth(3).get_by_text("(3)", exact=True).click()
    expect(table.get_by_text("Bea", exact=True)).to_be_visible()

    def x(loc):
        return loc.bounding_box()["x"]

    def wait_for_positions(pinned, moving, pinned_x, moving_x):
        page.wait_for_function("""([pin, move, start, end]) =>
            Math.abs(pin.getBoundingClientRect().x - start) < 2 &&
            Math.abs(move.getBoundingClientRect().x - end) < 2""",
            arg=[pinned.element_handle(), moving.element_handle(), pinned_x, moving_x])
    def scroll(delta):
        table.get_by_role("columnheader", name="Member").evaluate(
            """(el, dx) => { for (let n = el; n; n = n.parentElement) {
              if (n.scrollWidth > n.clientWidth && ['auto','scroll'].includes(getComputedStyle(n).overflowX)) {
                n.scrollLeft += dx; return;
              }
            } throw Error('No inline scroll viewport') }""", delta)
    label = groups.nth(3).get_by_text("Core", exact=True)
    x_button, x_label = x(core), x(label)
    member = table.get_by_role("columnheader", name="Member")
    x_member = x(member)
    scroll(120)
    wait_for_positions(core, member, x_button, x_member - 120)
    assert abs(x(core) - x_button) < 2 and abs(x(label) - x_label) < 2
    scroll(-120)
    page.get_by_role("button", name="Change headings").click()
    custom = table.get_by_text("Core · 3 open", exact=True)
    expect(custom).to_be_visible()
    x_custom, x_button = x(custom), x(core)
    scroll(120)
    wait_for_positions(core, custom, x_button, x_custom - 120)
    core.click()
    expect(table.get_by_text("Core · 3 closed", exact=True)).to_have_count(1)
    page.get_by_role("button", name="Change headings").click()
    expect(groups.nth(3).get_by_text("(3)", exact=True)).to_have_count(1)
    expect(toggle("Expand group Core")).to_have_attribute("aria-expanded", "false")
    page.get_by_role("button", name="Clear data").click()
    expect(table.get_by_text("No data", exact=True)).to_be_visible()
    expect(table.get_by_role("button")).to_have_count(0)
    print("Group order, counts, keyboard focus, row press, original cells and pinned headings passed.")
