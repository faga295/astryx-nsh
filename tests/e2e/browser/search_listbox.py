"""Exercise caller-defined result-list layouts in the installed search widgets."""
import argparse
from pathlib import Path
from playwright.sync_api import expect
from helpers.editor_sample import editor_sample
from helpers.installed_sample import installed_sample

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--browser", choices=["chromium", "webkit"], default="chromium")
parser.add_argument("--editor", action="store_true")
args = parser.parse_args()
fixture = Path(__file__).resolve().parents[1] / "fixtures/SearchListbox.tsx"
sample = (editor_sample(fixture.read_text(), args.browser, "typeahead") if args.editor
          else installed_sample(fixture, browser_name=args.browser, package_modules=True))
with sample as page:
    for field_name, prefix, result in [
        ("Fruit", "Single", "Picked See all results"),
        ("Basket", "Multi", "Basket contains See all results"),
    ]:
        field = page.get_by_role("combobox", name=field_name, exact=True)
        field.focus()
        expect(page.get_by_text(field_name + " loads 1 events", exact=True)).to_be_visible()
        expect(field).to_have_attribute("aria-expanded", "false")
        expect(page.get_by_role("listbox")).to_have_count(0)
        page.get_by_role("button", name="Reload " + field_name).click()
        expect(page.get_by_role("option", name="Apple", exact=True)).to_be_visible()
        expect(page.get_by_text(field_name + " loads 2 events +", exact=True)).to_be_visible()
        field.fill("pending")
        expect(page.get_by_text(prefix + " results for pending", exact=True)).to_be_visible()
        expect(page.get_by_text("Arrow keys move", exact=True)).to_be_visible()
        expect(page.get_by_text(field_name + " search pending", exact=True)).to_be_visible()
        expect(page.get_by_text("Searching", exact=True)).to_be_visible()
        field.fill("none")
        expect(page.get_by_text("Search complete with no matches", exact=True)).to_be_visible()
        empty = page.get_by_role("option", name="No results found", exact=True)
        expect(empty).to_be_disabled()
        field.fill("stream")
        lists = page.get_by_role("listbox")
        highlighted = lists.get_by_role("option", name="Apricot", exact=True)
        expect(highlighted).to_be_visible()
        field.press("ArrowDown")
        expect(field).to_have_attribute("aria-activedescendant", highlighted.get_attribute("id"))
        original_list = lists.element_handle()
        original_option = highlighted.element_handle()

        def assert_same_nodes():
            assert lists.evaluate("(el, old) => el === old", original_list)
            assert highlighted.evaluate("(el, old) => el === old", original_option)

        page.get_by_text(prefix + " results for stream", exact=True).hover()
        expect(lists.get_by_role("option", name="Pear")).to_be_visible()
        expect(field).to_have_attribute("aria-activedescendant", highlighted.get_attribute("id"))
        assert_same_nodes()
        page.get_by_text("Searching", exact=True).hover()
        expect(page.get_by_text("Arrow keys move", exact=True)).to_be_visible()
        expect(lists.get_by_role("option")).to_have_count(4)
        assert_same_nodes()
        expect(field).to_have_attribute("aria-activedescendant", highlighted.get_attribute("id"))
        page.mouse.move(0, 0)
        field.fill("dismiss")
        expect(page.get_by_text(prefix + " results for dismiss", exact=True)).to_be_visible()
        page.get_by_text("Arrow keys move", exact=True).hover()
        expect(lists).to_have_count(0)
        page.mouse.move(0, 0)
        field.fill("pending")
        expect(page.get_by_text(field_name + " search pending", exact=True)).to_be_visible()
        expect(field).to_have_attribute("aria-expanded", "false")
        expect(lists).to_have_count(0)
        field.fill("ap")
        header = page.get_by_text(prefix + " results for ap", exact=True)
        footer = page.get_by_text("Arrow keys move", exact=True)
        expect(header).to_be_visible()
        expect(footer).to_be_visible()
        expect(lists).to_have_count(1)
        expect(lists.get_by_role("option")).to_have_count(3)
        assert not lists.get_by_text(prefix + " results for ap", exact=True).count()
        assert not lists.get_by_text("Arrow keys move", exact=True).count()
        assert header.bounding_box()["y"] < lists.bounding_box()["y"] < footer.bounding_box()["y"]
        expect(field).to_be_focused()
        expect(field).to_have_attribute("aria-controls", lists.get_attribute("id"))
        field.press("ArrowDown")
        field.press("ArrowDown")
        final_option = lists.get_by_role("option", name="See all results")
        expect(field).to_have_attribute("aria-activedescendant", final_option.get_attribute("id"))
        field.press("Enter")
        expect(page.get_by_text(result, exact=True)).to_be_visible()
        expect(lists).to_have_count(0)
        print(field_name, "wrapped the native list, reported pending/empty states and selected the last option.")
