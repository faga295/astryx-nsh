"""Exercise optimistic narrowing, empty messages and out-of-order palette replies."""
import argparse
import re
from playwright.sync_api import expect
from helpers.installed_sample import installed_sample

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--require-rich-block-announcement", action="store_true",
                    help="require separate block labels to have a word boundary, as in upstream")
args = parser.parse_args()
with installed_sample("tests/e2e/fixtures/PaletteSearch.tsx") as page:
    field = page.get_by_role("combobox", name="Search commands")
    options = page.get_by_role("option")
    def results(*labels):
        expect(options).to_have_text(list(labels))
    def spoken(words):
        return page.get_by_role("status", name=words, exact=True)
    def button(label):
        return page.get_by_role("button", name=label, exact=True)
    def finish(query):
        button(f"Finish [{query}]").click()
        expect(page.get_by_text(f"Finished [{query}]", exact=True)).to_be_visible()

    def cancels():
        return page.get_by_text(re.compile("^Cancellations ")).inner_text().split()[-1]
    results("Apple", "Plum", "Plan")
    assert cancels() == "A", cancels()
    plum = page.get_by_role("option", name="Plum", exact=True)
    expect(field).to_have_attribute("aria-activedescendant", plum.get_attribute("id"))
    field.fill("  PLU ")
    expect(button("Finish [  PLU ]")).to_be_visible()
    results("Plum")
    expect(spoken("Loading")).to_have_count(1)
    assert field.get_attribute("aria-activedescendant") is None
    field.fill("pl")
    expect(button("Finish [pl]")).to_be_visible()
    results("Apple", "Plum", "Plan")
    finish("pl")
    results("Answer pl")
    expect(spoken("1 result")).to_have_count(1)
    finish("  PLU ")
    results("Answer pl")
    field.fill("missing")
    expect(button("Finish [missing]")).to_be_visible()
    expect(spoken("Loading")).to_have_count(1)
    expect(page.get_by_role("status").filter(has_text="Nothing here")).to_have_count(0)
    finish("missing")
    empty = page.get_by_text("Nothing here", exact=True)
    expect(empty).to_be_visible()
    region = page.get_by_role("status").filter(has_text="Nothing here")
    expect(region).to_have_count(1)
    words = region.text_content()
    print("Rich empty announcement:", repr(words))
    assert words in ("Nothing here Try another name", "Nothing hereTry another name"), words
    if args.require_rich_block_announcement:
        expect(spoken("Nothing here Try another name")).to_have_count(1)
    original = empty.element_handle()
    field.fill("pending")
    expect(button("Finish [pending]")).to_be_visible()
    expect(empty).to_be_visible()
    expect(spoken("Loading")).to_have_count(1)
    expect(page.get_by_role("status").filter(has_text="Nothing here")).to_have_count(0)
    assert original.evaluate("node => node.isConnected"), "pending query replaced the empty content"
    previous = cancels()
    button("Switch source").click()
    results("New pending")
    assert cancels() == previous + "AB", cancels()
    expect(field).to_have_value("pending")
    finish("pending")
    results("New pending")
    live = spoken("1 result").evaluate_handle("""node => {
        const messages = [];
        const observer = new MutationObserver(() => messages.push(node.textContent));
        observer.observe(node, {subtree: true, childList: true, characterData: true});
        return {observer, messages};
    }""")
    field.fill("instant")
    results("New instant")
    expect(spoken("1 result")).to_have_count(1)
    instant = live.evaluate("log => {log.observer.disconnect(); return log.messages}")
    assert "Loading" not in instant, instant
    assert "1 result" in instant, f"Repeated count was never published for the new query: {instant}"
    field.fill("many")
    results("Apple", "Plum")
    expect(spoken("2 results")).to_have_count(1)
    button("Switch source").click()
    field.fill("failed")
    expect(empty).to_be_visible()
    expect(region).to_have_count(1)
    expect(options).to_have_count(0)
    field.fill("late")
    expect(button("Finish [late]")).to_be_visible()
    previous = cancels()
    button("Hide palette").click()
    expect(field).to_have_count(0)
    assert cancels() == previous + "A", cancels()
    finish("late")
    button("Show palette").click()
    expect(field).to_have_value("")
    results("Apple", "Plum", "Plan")
    assert cancels() == previous + "AA", cancels()
    field.focus()
    field.press("Escape")
    expect(field).to_have_count(0)
    assert cancels() == previous + "AAAA", cancels()
print("Palette narrowing, widening, stable empty content, source replacement and late replies passed.")
