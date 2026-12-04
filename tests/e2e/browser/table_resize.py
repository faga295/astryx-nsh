"""Check the resize boundary, the widths the user sees, and the commit payload."""
import argparse
import json
import re
from playwright.sync_api import expect
from helpers.installed_sample import installed_sample


parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--require-separator", action="store_true")
args = parser.parse_args()

with installed_sample("docs/examples/table/column-resize") as page:
    table = page.get_by_role("table", name="Projects")
    header = lambda name: table.get_by_role("columnheader", name=name, exact=True)
    grip = lambda name: table.get_by_role("slider", name="Resize column " + name)
    project, owner = grip("Project"), grip("Owner")
    expect(table.get_by_role("slider")).to_have_count(2)
    expect(project).to_have_attribute("aria-orientation", "vertical")
    expect(project).to_have_attribute("aria-valuenow", "120")
    expect(owner).to_be_visible()
    assert float(owner.get_attribute("aria-valuenow")) == header("Owner").bounding_box()["width"]
    assert float(owner.get_attribute("aria-valuemax")) >= float(owner.get_attribute("aria-valuenow"))
    expect(project).to_have_attribute("aria-valuetext", "120 pixels")
    rows = table.get_by_role("row")
    expect(rows.first.get_by_role("columnheader", name="Project")).to_be_visible()
    expect(rows.last.get_by_role("cell", name="Design")).to_be_visible()
    head_box = header("Project").bounding_box()
    control_box = project.bounding_box()
    assert abs(control_box["x"] + control_box["width"] - head_box["x"] - head_box["width"]) <= 1
    last_row = table.get_by_role("row").filter(has=page.get_by_role("cell", name="Design", exact=True)).bounding_box()
    assert abs(control_box["y"] + control_box["height"] - last_row["y"] - last_row["height"]) <= 1
    project.focus()
    page.keyboard.press("ArrowRight")
    expect(project).to_have_attribute("aria-valuenow", "130")
    expect(project).to_be_focused()
    expect(page.get_by_text("Commits 1", exact=True)).to_be_visible()
    widths = json.loads(page.get_by_text(re.compile(r"^Widths \{")).inner_text()[7:])
    assert set(widths) == {"name", "owner"} and widths["name"] == 130
    assert header("Project").bounding_box()["width"] == 130
    assert table.get_by_role("cell", name="Design", exact=True).bounding_box()["width"] == 130
    page.keyboard.press("Shift+ArrowRight")
    expect(project).to_have_attribute("aria-valuenow", "180")
    page.keyboard.press("Home")
    expect(project).to_have_attribute("aria-valuenow", "120")
    page.keyboard.press("End")
    expect(page.get_by_text("Commits 3", exact=True)).to_be_visible()
    page.get_by_role("button", name="Toggle upper limit").click()
    project.focus()
    page.keyboard.press("End")
    expect(project).to_have_attribute("aria-valuenow", "300")
    page.get_by_role("button", name="Restore widths").click()
    expect(project).to_have_attribute("aria-valuenow", "150")
    baseline = header("Owner").bounding_box()["width"]
    box = owner.bounding_box()
    x, y = box["x"] + box["width"] / 2, last_row["y"] + 8
    page.mouse.move(x, y)
    page.mouse.down()
    page.mouse.move(x + 26, y, steps=8)
    assert abs(header("Owner").bounding_box()["width"] - baseline - 26) < 1
    expect(page.get_by_text("Commits 4", exact=True)).to_be_visible()
    page.mouse.up()
    expect(page.get_by_text("Commits 5", exact=True)).to_be_visible()
    assert abs(float(owner.get_attribute("aria-valuenow")) - baseline - 26) < 1
    print("Live column widths, measured range, keyboard steps and limits, focus, external control and pointer commit passed.")
    if args.require_separator:
        expect(table.get_by_role("separator")).to_have_count(2)

with installed_sample("docs/examples/table/column-resize", rtl=True) as page:
    table = page.get_by_role("table", name="Projects")
    header = table.get_by_role("columnheader", name="Project", exact=True)
    grip = table.get_by_role("slider", name="Resize column Project")
    expect(grip).to_be_visible()
    assert abs(grip.bounding_box()["x"] - header.bounding_box()["x"]) <= 1
    grip.focus()
    page.keyboard.press("ArrowLeft")
    expect(grip).to_have_attribute("aria-valuenow", "130")
    page.keyboard.press("ArrowRight")
    expect(grip).to_have_attribute("aria-valuenow", "120")
    print("RTL trailing edge and physical arrow direction passed.")

with installed_sample("docs/examples/table/column-resize", touch=True) as page:
    grip = page.get_by_role("slider", name="Resize column Project")
    expect(grip).to_be_visible()
    assert page.evaluate("matchMedia('(pointer: coarse)').matches")
    assert grip.evaluate("""el => {
        const {x, y, width, height} = el.getBoundingClientRect();
        return !el.contains(el.getRootNode().elementFromPoint(x + width / 2, y + height / 2));
    }""")
    grip.focus()
    page.keyboard.press("ArrowRight")
    expect(grip).to_have_attribute("aria-valuenow", "130")
    print("Coarse pointer leaves the boundary free for touch while keyboard resizing remains available.")
