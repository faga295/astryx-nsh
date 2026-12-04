"""Verify a picker's initial scroll, pointer highlight, focus and rendered option names."""
import argparse
import re
from playwright.sync_api import expect
from helpers.installed_sample import installed_sample

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--browser", choices=["chromium", "webkit"], default="chromium")
args = parser.parse_args()

with installed_sample("tests/e2e/fixtures/PalettePicker.tsx", browser_name=args.browser, locale="en-US") as page:
    query = page.get_by_role("combobox", name="Search commands")
    options = page.get_by_role("listbox").get_by_role("option")
    # Inspect the option and its nearest scrollport without scrolling them into view.
    geometry = """row => {
        let port = row.parentElement;
        while (port && !(/auto|scroll/.test(getComputedStyle(port).overflowY)
                && port.scrollHeight > port.clientHeight)) port = port.parentElement;
        if (!port) throw Error('No scrolling ancestor for option');
        const rect = row.getBoundingClientRect(), clip = port.getBoundingClientRect();
        return {offset: port.scrollTop, visible: rect.top >= clip.top - 1 && rect.bottom <= clip.bottom + 1};
    }"""

    def active(index):
        row = options.nth(index)
        expect(row).to_have_attribute("id", re.compile(r".+"))
        expect(query).to_have_attribute("aria-activedescendant", row.get_attribute("id"))

    preselected = options.nth(30)
    page.get_by_role("button", name="Open inline picker").click()
    expect(preselected).to_have_attribute("aria-selected", "true")
    active(30)
    assert preselected.evaluate(geometry) == {"offset": 0, "visible": False}
    query.focus()
    options.nth(1).get_by_text("Run 1", exact=True).hover()
    active(1)
    expect(query).to_be_focused()
    expect(preselected).to_have_attribute("aria-selected", "true")
    assert options.nth(1).evaluate(geometry)["offset"] == 0
    query.press("Enter")
    expect(page.get_by_text("Chosen [1]", exact=True)).to_be_visible()

    page.get_by_role("button", name="Open modal picker").click()
    expect(preselected).to_have_attribute("aria-selected", "true")
    active(30)
    expect(query).to_be_focused()
    page.wait_for_function("row => (" + geometry + ")(row).visible", arg=preselected.element_handle(), timeout=5000)
    expect(preselected).to_have_accessible_name("Current 30")
    query.press("PageUp")
    active(0)
    expect(preselected).to_have_attribute("aria-selected", "true")
    first = page.get_by_role("option", name="Run 0", exact=True)
    page.wait_for_function("row => (" + geometry + ")(row).visible", arg=first.element_handle())
    first.click()
    expect(query).to_have_count(0)
    expect(page.get_by_text("Chosen [0]", exact=True)).to_be_visible()
    print("Inline and modal picker scrolling, pointer and keyboard selection, focus and rendered names passed.")

    page.get_by_role("button", name="Open inline dialog").click()
    field = page.locator("input").and_(page.get_by_label("Standalone command", exact=True))
    end = page.get_by_role("option", name="Standalone end")
    expect(end).to_be_attached()
    expect(field).not_to_be_focused()
    assert end.evaluate(geometry) == {"offset": 0, "visible": False}
    toggle = page.get_by_role("button", name="Toggle highlight")
    toggle.click()
    toggle.click()
    page.wait_for_function("row => (" + geometry + ")(row).visible", arg=end.element_handle())
    print("Inline dialog preserved initial focus and scroll, then revealed the newly highlighted standalone option.")
