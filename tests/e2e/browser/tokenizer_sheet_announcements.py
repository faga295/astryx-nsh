"""Read the sheet's rendered live region through the installed WASM package."""
from playwright.sync_api import expect

from helpers.installed_sample import installed_sample

with installed_sample("tests/e2e/fixtures/TokenizerSheetSearch.tsx") as page:
    def open_sheet(name):
        page.get_by_role("button", name=name, exact=True, expanded=False).click()
        return page.get_by_role("dialog", name=name, exact=True)

    panel = open_sheet("People")
    search = panel.get_by_role("textbox", name="Search People")
    def message(words):
        return panel.get_by_role("status", name=words, exact=True)

    live_updates = panel.evaluate_handle("""dialog => {
        const messages = [];
        const observer = new MutationObserver(() => {
            for (const region of dialog.querySelectorAll('[aria-live="polite"]')) {
                if (region.textContent) messages.push(region.textContent);
            }
        });
        observer.observe(dialog, {subtree: true, childList: true, characterData: true});
        return {messages, observer};
    }""")
    page_live = search.evaluate_handle("""el => {
        const region = el.getRootNode().querySelector('.nsh-live');
        const edits = [];
        const observer = new MutationObserver(records => {
            for (const record of records)
                for (const node of record.addedNodes)
                    if (/^(Added|Removed|All items removed)/.test(node.textContent))
                        edits.push(node.textContent);
        });
        observer.observe(region, {childList: true});
        return {edits, observer};
    }""")
    search.fill("te")
    # The capped list contains Terry, plus Tessa who was selected on opening.
    # Only Teo counts as a hidden match. Tessa also occurs beyond the source cap.
    expect(message("3 results")).to_have_count(1)
    instant_messages = live_updates.evaluate("log => log.messages")
    assert not any("Loading" in words for words in instant_messages), instant_messages
    live_updates.evaluate("log => log.observer.disconnect()")
    expect(panel.get_by_role("checkbox")).to_have_count(2)
    expect(panel.get_by_role("checkbox", name="Teo")).to_have_count(0)
    panel.get_by_role("checkbox", name="Terry").click()
    expect(message("Added Terry")).to_have_count(1)
    panel.get_by_role("checkbox", name="Tessa").click()
    expect(message("Removed Tessa")).to_have_count(1)
    search.fill("slow")
    expect(panel.get_by_role("img", name="Loading")).to_be_visible()
    expect(message("Loading")).to_have_count(1)
    search.fill("q")
    expect(panel.get_by_role("img", name="Loading")).to_have_count(0)
    expect(panel.get_by_text("Try a surname")).to_have_count(0)
    expect(page.get_by_text("Late replies: 1", exact=True)).to_be_attached()
    expect(panel.get_by_role("checkbox", name="Late answer")).to_have_count(0)
    expect(message("1 result")).to_have_count(0)
    search.fill("nothing")
    expect(message("Try a surname")).to_have_count(1)
    expect(panel.get_by_role("checkbox")).to_have_count(0)
    search.fill("te")
    expect(message("3 results")).to_have_count(1)
    panel.get_by_role("button", name="Save").click()
    panel = open_sheet("Places")
    search = panel.get_by_role("textbox", name="Search Places")
    expect(search).to_be_visible()
    expect(panel.get_by_text("No results found")).to_have_count(0)
    search.fill("te")
    terry = panel.get_by_role("checkbox", name="Terry")
    terry.focus()
    # Deliver a new query while the row still owns keyboard focus.
    def query_while_focused(query):
        search.evaluate("""(input, query) => {
            input.value = query;
            input.dispatchEvent(new Event('input', {bubbles: true}));
        }""", query)
    query_while_focused("terry")
    expect(panel.get_by_role("checkbox")).to_have_count(1)
    expect(terry).to_be_focused()
    query_while_focused("teo")
    expect(panel.get_by_role("checkbox", name="Teo")).to_be_visible()
    expect(search).to_be_focused()
    save = panel.get_by_role("button", name="Save")
    save.focus()
    query_while_focused("missing")
    expect(message("No results found Try a different search.")).to_have_count(1)
    expect(save).to_be_focused()
    expect(panel.get_by_role("heading", name="No results found")).to_be_visible()
    save.click()
    assert page_live.evaluate("log => log.edits") == [], "sheet edits were also announced on the page"
    page_live.evaluate("log => log.observer.disconnect()")
    panel = open_sheet("Directory")
    items = panel.get_by_role("list").get_by_role("listitem")
    expect(items).to_have_count(50)
    last = items.nth(49).get_by_role("checkbox", name="Member 50", exact=True)
    last.evaluate("el => el.focus({preventScroll: true})")
    expect(last).to_be_focused()
    expect(last).to_be_disabled()
    expect(items).to_have_count(65)
    page.keyboard.press("Tab")
    expect(items.nth(50).get_by_role("checkbox", name="Member 51", exact=True)).to_be_focused()
    expect(items.last.get_by_role("checkbox")).to_have_accessible_name("Member 65")
print("Modal announcements cover capped results, draft edits, a pending request and both empty states.")
