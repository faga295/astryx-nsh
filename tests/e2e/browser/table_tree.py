"""Verify tree-table controls against their actual rows in the Web runtime."""
import argparse
from pathlib import Path
import re

from playwright.sync_api import expect

from helpers.installed_sample import installed_sample
from helpers.editor_sample import editor_sample

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--browser", choices=["chromium", "webkit"], default="chromium")
parser.add_argument("--require-all-direct-children", action="store_true",
                    help="also require the upstream multi-child accessibility relation")
parser.add_argument("--playground-root", action="store_true",
                    help="run the tree example through the editor using only package root imports")
args = parser.parse_args()
example = Path(__file__).resolve().parents[3] / "docs/examples/table/tree-state"
if args.playground_root:
    source = (example / "App.tsx").read_text().replace('from "astryx-nsh/Table"', 'from "astryx-nsh"')
    sample = editor_sample(source, args.browser, "table")
else:
    sample = installed_sample(example, browser_name=args.browser, locale="en-US")
with sample as page:
    table = page.get_by_role("table", name="Folders")
    def button(label):
        return table.get_by_role("button", name=label, exact=True)
    def row(label):
        return table.get_by_role("row").filter(has=page.get_by_text(label, exact=True))

    session = page.context.new_cdp_session(page) if args.browser == "chromium" else None

    def check_accessible_rows(control, dom_ids):
        if session is None:
            return
        nodes = session.send("Accessibility.getFullAXTree")["nodes"]
        label = control.get_attribute("aria-label")
        button_node, = (node for node in nodes if node["role"]["value"] == "button"
                        and node.get("name", {}).get("value") == label)
        targets = next((prop["value"]["relatedNodes"] for prop in button_node["properties"]
                        if prop["name"] == "controls"), [])
        rows = {node["backendDOMNodeId"] for node in nodes if node["role"]["value"] == "row"}
        assert all(target["backendDOMNodeId"] in rows for target in targets), targets
        assert sorted(target["idref"] for target in targets) == sorted(dom_ids), targets
        print(f"{label} controls {len(targets)} accessible rows in Chromium.")

    missing_relations = []
    def direct_children(control, expected, when):
        ids = (control.get_attribute("aria-controls") or "").split()
        check_accessible_rows(control, ids)
        found = {name for name in expected if row(name).evaluate(
            "(row, ids) => ids.some(id => row.getRootNode().getElementById(id) === row)", ids)}
        # Reject extra IDREFs too, including descendants, duplicates and stale rows.
        if found != expected or len(ids) != len(expected):
            message = (f"{when}: Projects must control exactly its direct children. "
                       f"Expected {expected}, found {found}, IDREFs {ids}.")
            if ids:
                raise AssertionError(message)
            missing_relations.append(message)

    root = button("Collapse Projects")
    docs = button("Expand Docs")
    expect(root).to_have_attribute("aria-expanded", "true")
    expect(docs).to_have_attribute("aria-expanded", "false")
    expected_children = {"Design", "Docs"}
    direct_children(root, expected_children, "Before expanding Docs")
    assert docs.get_attribute("aria-controls") is None
    assert abs(docs.bounding_box()["x"] - root.bounding_box()["x"] - 16) < 1
    design_label = row("Design").get_by_text("Design", exact=True)
    docs_label = row("Docs").get_by_text("Docs", exact=True)
    assert abs(design_label.bounding_box()["x"] - docs_label.bounding_box()["x"]) < 1
    button("Toggle review").click()
    expect(table.get_by_role("img", name="In review")).to_be_visible()
    expect(docs).to_be_visible()

    text = row("Projects").get_by_text("Projects", exact=True)
    box = text.bounding_box()
    y = box["y"] + box["height"] / 2
    page.mouse.move(box["x"] + 1, y)
    page.mouse.down()
    page.mouse.move(box["x"] + box["width"] - 1, y, steps=14)
    page.mouse.up()
    assert text.evaluate("el => el.ownerDocument.getSelection().toString().trim()")
    expect(root).to_be_visible()
    text.evaluate("el => el.ownerDocument.getSelection().removeAllRanges()")

    docs.focus()
    page.keyboard.press("Enter")
    opened = button("Collapse Docs")
    child = row("API")
    expect(opened).to_be_focused()
    expect(opened).to_have_attribute("aria-expanded", "true")
    expect(opened).to_have_attribute("aria-controls", re.compile(r".+"))
    assert opened.get_attribute("aria-controls") == child.get_attribute("id")
    check_accessible_rows(opened, [child.get_attribute("id")])
    direct_children(root, expected_children, "After expanding Docs")
    page.keyboard.press("Space")
    expect(docs).to_be_focused()
    expect(child).to_have_count(0)

    button("Expand all rows").click()
    expect(child).to_be_visible()
    root.click()
    expect(child).to_have_count(0)
    collapsed = button("Expand Projects")
    assert not collapsed.get_attribute("aria-controls")
    collapsed.click()
    expect(child).to_be_visible()
    direct_children(root, expected_children, "After reopening Projects")
    button("Collapse all rows").click()
    row("Projects").get_by_text("1", exact=True).click()
    expect(root).to_be_visible()
    page.get_by_role("button", name="Hide folder column").click()
    expect(table.get_by_role("columnheader").filter(has_text="Folder")).to_have_count(0)
    first_data_header = table.get_by_role("columnheader").filter(has_text="ID")
    expect(first_data_header.get_by_role("button", name="Expand all rows")).to_be_visible()
    print("Tree table keyboard, indentation, selection, single-child reference and column fallback passed.")
    if missing_relations:
        if args.require_all_direct_children:
            raise AssertionError("\n".join(missing_relations))
        print("Multi-child disclosure accessibility remains unaligned. " + missing_relations[0])
