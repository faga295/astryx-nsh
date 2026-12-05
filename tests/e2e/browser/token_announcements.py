"""Check which polite live region receives each Tokenizer edit."""
import argparse
from pathlib import Path
from playwright.sync_api import expect
from helpers.editor_sample import editor_sample
from helpers.installed_sample import installed_sample

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--browser", choices=["chromium", "webkit"], default="chromium")
parser.add_argument("--editor", action="store_true")
args = parser.parse_args()
fixture = Path(__file__).resolve().parents[1] / "fixtures/TokenAnnouncements.tsx"
sample = (editor_sample(fixture.read_text(), args.browser, "tokenizer") if args.editor
          else installed_sample(fixture, browser_name=args.browser, locale="en-US", package_modules=True))

with sample as page:
    field = page.get_by_role("combobox", name="People", exact=True)
    root = field.evaluate_handle("el => el.getRootNode().querySelector('.nsh-live')")
    root.evaluate("""el => {
        window.edits = [];
        new MutationObserver(records => {
            for (const record of records)
                for (const node of record.addedNodes)
                    if (/^(Added|Removed|All |Editable )/.test(node.textContent))
                        window.edits.push(node.textContent);
        }).observe(el, {childList:true});
    }""")

    def button(label):
        return page.get_by_role("button", name=label, exact=True)

    def option(label):
        return page.get_by_role("option", name=label, exact=True)

    edits = []
    def heard(words):
        edits.append(words)
        page.wait_for_function("words => window.edits.includes(words)", arg=words)
        assert page.evaluate("window.edits") == edits

    field.focus()
    option("Bob").click()
    heard("Added Bob")
    button("Remove Bob").click()
    heard("Removed Bob")
    field.fill("Nova")
    option('Create "Nova"').click()
    heard("Added Nova")
    field.press("Backspace")
    heard("Removed Nova")
    # Removing Alice, Bob, Alice in the same frame coalesces and deduplicates into one page write.
    button("Remove burst").click()
    heard("Removed Alice Removed Bob")
    button("Set People").click()
    expect(page.get_by_text("People selection Alice,Bob", exact=True)).to_be_visible()
    button("Clear all").click()
    heard("All items removed")
    button("Load filters").click()
    button("Clear all").click()
    heard("All filters removed")
    expect(page.get_by_text("Filters left 0", exact=True)).to_be_visible()
    button("Load locked filter").click()
    button("Clear all").click()
    heard("Editable filters removed")
    expect(page.get_by_text("Filters left 1", exact=True)).to_be_visible()
    expect(button("Clear all")).to_have_count(0)

    for kind in ["dialog", "drawer"]:
        button("Open " + kind).click()
        modal = page.get_by_role("dialog", name="Edit in " + kind)
        inside = modal.get_by_role("combobox", name=kind.capitalize() + " people", exact=True)
        inside.focus()
        option("Bob").click()
        expect(modal.get_by_role("status", name="Added Bob", exact=True)).to_have_count(1)
        modal.get_by_role("button", name="Remove Bob", exact=True).click()
        expect(modal.get_by_role("status", name="Removed Bob", exact=True)).to_have_count(1)
        if kind == "drawer":
            expect(modal.get_by_role("status", name="Removed Bob", exact=True)).to_have_count(0, timeout=4000)
        if inside.get_attribute("aria-expanded") == "true":
            inside.press("Escape")
        if kind == "dialog":
            button("Edit nested tags").click()
            inner = page.get_by_role("dialog", name="Nested tags")
            inner.get_by_role("combobox", name="Inner people", exact=True).focus()
            option("Alice").click()
            expect(inner.get_by_role("status", name="Added Alice", exact=True)).to_have_count(1)
            inner_field = inner.get_by_role("combobox", name="Inner people", exact=True)
            if inner_field.get_attribute("aria-expanded") == "true":
                inner_field.press("Escape")
            button("Close nested").click()
            expect(inner).to_have_count(0)
            expect(modal.get_by_role("status", name="Added Alice", exact=True)).to_have_count(0)
            button("Edit closing tags").click()
            inner = page.get_by_role("dialog", name="Nested tags")
            inner_field = inner.get_by_role("combobox", name="Inner people", exact=True)
            inner_field.focus()
            option("Alice").click()
            expect(inner.get_by_role("status", name="Added Alice", exact=True)).to_have_count(1)
            if inner_field.get_attribute("aria-expanded") == "true":
                inner_field.press("Escape")
            inner.get_by_role("button", name="Remove Alice", exact=True).click()
            expect(inner).to_have_count(0)
            expect(modal.get_by_role("status", name="Removed Alice", exact=True)).to_have_count(1)
        modal.get_by_role("button", name="Done", exact=True).click()
        expect(modal).to_have_count(0)
    assert page.evaluate("window.edits") == edits

print("Added, created, removed and cleared tokens, read-only filters and modal announcements passed.")
