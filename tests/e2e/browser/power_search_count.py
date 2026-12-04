"""Check which live region receives PowerSearch result counts at each step."""
import argparse
from pathlib import Path
from playwright.sync_api import expect
from helpers.editor_sample import editor_sample
from helpers.installed_sample import installed_sample

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--browser", choices=["chromium", "webkit"], default="chromium")
parser.add_argument("--editor", action="store_true")
args = parser.parse_args()
fixture = Path(__file__).resolve().parents[1] / "fixtures/PowerSearchCount.tsx"
sample = (editor_sample(fixture.read_text(), args.browser, "power-search") if args.editor
          else installed_sample(fixture, browser_name=args.browser, locale="en-US", package_modules=True))

with sample as page:
    def button(name):
        return page.get_by_role("button", name=name, exact=True)

    def dialog(name):
        return page.get_by_role("dialog", name=name, exact=True)

    def change():
        page.keyboard.press("Control+Alt+r")

    def notice(panel, words):
        expect(panel.get_by_role("status", name=words, exact=True)).to_be_attached()

    expect(page.get_by_text("12 results", exact=True)).to_be_visible()
    shared = page.locator(".nsh-live")
    messages = shared.evaluate_handle("""region => {
        const messages = [];
        const observer = new MutationObserver(records => {
          for (const record of records)
            for (const node of record.addedNodes) {
              const root = region.getRootNode();
              messages.push([node.textContent, root.activeElement?.getAttribute("aria-label")]);
            }
        });
        observer.observe(region, {childList: true});
        return messages;
    }""")
    def shared_counts():
        return messages.evaluate("log => log.map(entry => entry[0]).filter(s => /result|matches/.test(s))")

    expect(shared).not_to_contain_text("12 results")
    change()
    expect(shared).to_contain_text("1 result")
    change()  # Number 1 and the caller's string produce the same words.
    change()
    expect(shared).to_contain_text("3 results")
    assert shared_counts() == ["1 result", "3 results"], shared_counts()

    button("Projects Name: contains Ada").click()
    manage = dialog("Filters")
    change()
    notice(manage, "About five matches")
    manage.get_by_role("button", name="Add filter", exact=True).click()
    fields = dialog("Add filter")
    change()  # No count.
    change()
    notice(fields, "0 results")
    fields.get_by_role("button", name="Name", exact=True).click()
    value = dialog("Name contains")
    change()
    notice(value, "1,234 results")
    assert shared_counts() == ["1 result", "3 results"], shared_counts()
    value.get_by_role("button", name="Cancel", exact=True).click()
    expect(fields.get_by_role("button", name="Name", exact=True)).to_be_focused()
    fields.get_by_role("button", name="Starred", exact=True).click()
    notice(manage, "Added Starred is set")
    manage.get_by_role("button", name="Remove Starred filter").click()
    notice(manage, "Removed Starred is set")
    manager_node = manage.element_handle()
    manage.get_by_role("button", name="Clear all", exact=True).click()
    alert = page.get_by_role("alertdialog")
    change()
    expect(alert).to_be_visible()
    assert not manager_node.evaluate("""el =>
        [...el.querySelectorAll('[aria-live="polite"]')].some(region => region.textContent === '1 result')""")
    alert.get_by_role("button", name="Keep filters", exact=True).click()
    notice(manage, "1 result")
    manage.get_by_role("button", name="Remove Name filter", exact=True).click()
    notice(manage, "Removed Name contains Ada")
    manage.get_by_role("button", name="Done", exact=True).click()
    expect(shared).to_contain_text("240 results")
    expect(button("Projects Find projects")).to_be_focused()
    assert messages.evaluate("log => log.find(entry => entry[0] === '240 results')[1]") == "Projects Find projects"
    assert shared_counts() == ["1 result", "3 results", "240 results"], shared_counts()

    button("Open settings").click()
    host = dialog("Settings")
    expect(host.get_by_text("12 results", exact=True)).to_be_visible()
    host.get_by_role("button", name="Switch mode").click()
    expect(host.get_by_role("combobox", name="Hosted projects")).to_be_visible()
    change()
    notice(host, "1 result")
    host.get_by_role("button", name="Switch mode").click()
    change()
    change()
    notice(host, "3 results")
    button("Hosted projects Name: contains Ada").click()
    change()
    notice(manage, "About five matches")
    manage.get_by_role("button", name="Clear all").click()
    alert.get_by_role("button", name="Clear filters").click()
    notice(manage, "All filters removed")
    page.keyboard.press("Control+Alt+m")
    expect(manage).to_be_visible()
    manage.get_by_role("button", name="Done", exact=True).click()
    notice(host, "240 results")
    expect(host.get_by_role("combobox", name="Hosted projects")).to_be_focused()
    page.keyboard.press("Control+Alt+m")
    expect(button("Hosted projects Find projects")).to_be_visible()
    host.get_by_role("button", name="Load fixed filter").click()
    button("Hosted projects Name: contains Ada Name: contains fixed").click()
    manage.get_by_role("button", name="Clear all").click()
    alert.get_by_role("button", name="Clear filters").click()
    notice(manage, "Editable filters removed")
    expect(manage.get_by_text("Name contains fixed", exact=True)).to_be_visible()
    assert shared_counts() == ["1 result", "3 results", "240 results"], shared_counts()
print("PowerSearch announced changed counts in the page, current filter sheet or containing dialog and held the committing update for the field.")
