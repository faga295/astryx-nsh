"""Exercise two independent palettes using the installed TSX context hook."""
import argparse
import json
from pathlib import Path
from playwright.sync_api import expect
from helpers.editor_sample import editor_sample
from helpers.installed_sample import installed_sample

parser = argparse.ArgumentParser()
parser.add_argument("--browser", choices=["chromium", "webkit"], default="chromium")
parser.add_argument("--editor", action="store_true")
parser.add_argument("--require-dom-context-ids", action="store_true")
args = parser.parse_args()

fixture = Path(__file__).resolve().parents[1] / "fixtures/PaletteContext.tsx"
sample = (editor_sample(fixture.read_text(), args.browser, "command-palette") if args.editor
          else installed_sample(fixture, browser_name=args.browser, package_modules=True))
with sample as page:
    def state(name, search="", value="", index=-1, options=("save", "overview"), results=("overview", "save"), busy=False):
        data = json.dumps([search, value, index, True, busy, options, results, True], separators=(",", ":"))
        expect(page.get_by_text(name + " state " + data, exact=True)).to_have_count(1)

    def button(label):
        return page.get_by_role("button", name=label, exact=True)

    expect(page.get_by_text("Outside palette", exact=True)).to_have_count(1)
    state("A")
    state("B")
    expect(page.get_by_text("A S", exact=True)).to_have_count(1)
    ids = [page.get_by_test_id(name + "-ids").get_attribute("aria-label").split() for name in ("A", "B")]
    assert len(set(ids[0] + ids[1])) == 4, ids
    assert ids[0] == ["file-commands", "file-commands-item-0"], ids
    query = page.get_by_role("combobox", name="A query")
    query.fill("sav")
    state("A", search="sav", options=("save",), results=("save",))
    expect(page.get_by_text("A observed [sav]", exact=True)).to_be_visible()
    state("B")
    query.fill("wait")
    state("A", search="wait", options=(), results=(), busy=True)
    state("B")
    button("A finish").click()
    state("A", search="wait")
    query.fill("")
    query.press("ArrowUp")
    state("A", index=0)
    query.press("ArrowUp")
    state("A", index=0)
    query.press("ArrowDown")
    state("A", index=1)
    query.press("ArrowDown")
    state("A", index=1)
    query.press("Tab")
    state("A")
    expect(query).not_to_be_focused()
    button("A highlight").click()
    state("A", index=1)
    button("A keys").click()
    state("A", index=0)
    bound_ids = [query.get_attribute(key) for key in ("aria-controls", "aria-activedescendant")]
    assert all(bound_ids)
    for idref in bound_ids:
        assert query.evaluate("(node, id) => !!node.getRootNode().getElementById(id)", idref)
    print("A context IDs", ids[0], "rendered ID references", bound_ids, flush=True)
    if args.require_dom_context_ids:
        assert ids[0] == bound_ids, "Context IDs must reference the rendered list and first option."
    button("A select").click()
    state("A", value="save", index=0)
    expect(page.get_by_text("A chosen save", exact=True)).to_have_count(1)
    button("A close").click()
    expect(query).to_have_count(0)
    button("Use old context").click()
    expect(page.get_by_text("A chosen save", exact=True)).to_have_count(1)
    state("B")
    button("B control").click()
    state("B", value="overview")
    button("B select").click()
    state("B", value="overview")
    expect(page.get_by_text("B chosen save", exact=True)).to_have_count(1)
    custom = page.get_by_role("textbox", name="Custom B query")
    custom.fill("over")
    state("B", search="over", value="overview", options=("overview",), results=("overview",))
    custom.press("ArrowDown")
    state("B", search="over", value="overview", index=0, options=("overview",), results=("overview",))
    custom.press("Enter")
    expect(custom).to_have_count(0)
    expect(page.get_by_text("B chosen overview", exact=True)).to_have_count(1)
print("Palette context state, original items, search, actions, keyboard and instance isolation passed.")
