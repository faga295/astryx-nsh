"""Opening or dismissing the field's sheet preserves the surrounding step."""
from playwright.sync_api import expect

from helpers.installed_sample import installed_sample

with installed_sample("tests/e2e/fixtures/TokenizerHostedSheet.tsx") as page:
    page.get_by_role("button", name="Open step").click()
    host = page.get_by_role("dialog", name="Value", exact=True)
    host_node = host.element_handle()
    trigger = host.get_by_role("button", name="Tags", exact=True, expanded=False)
    child = page.get_by_role("dialog", name="Tags", exact=True)
    trigger.click()
    expect(child).to_have_attribute("aria-modal", "true")
    assert host_node.evaluate("el => el.isConnected")
    search = child.get_by_role("textbox", name="Search Tags")
    save = child.get_by_role("button", name="Save", exact=True)
    page.wait_for_function("""dialog => {
        const focused = dialog.ownerDocument.activeElement;
        return dialog.contains(focused) && focused.tabIndex === -1
            && focused.contains(dialog.querySelector('input'));
    }""", arg=child.element_handle())
    page.keyboard.press("Shift+Tab")
    expect(save).to_be_focused()
    page.keyboard.press("Tab")
    expect(search).to_be_focused()
    page.keyboard.press("Shift+Tab")
    expect(save).to_be_focused()
    for _ in range(8):
        page.keyboard.press("Tab")
        assert child.evaluate("el => el.contains(el.ownerDocument.activeElement)")
    child.get_by_role("checkbox", name="Engineering").click()
    page.keyboard.press("Escape")
    page.get_by_role("alertdialog").get_by_role("button", name="Discard changes").click()
    expect(child).to_have_count(0)
    expect(trigger).to_be_focused()
    expect(host.get_by_text("Saved tags: Design", exact=True)).to_be_visible()
    page.keyboard.press("Space")
    clear = child.get_by_role("button", name="Clear all", exact=True)
    clear.click()
    page.get_by_role("alertdialog").get_by_role("button", name="Clear selection").click()
    expect(clear).to_be_focused()
    expect(clear).to_be_disabled()
    page.keyboard.press("Tab")
    expect(save).to_be_focused()
    page.keyboard.press("Space")
    expect(child).to_have_count(0)
    expect(trigger).to_be_focused()
    expect(host.get_by_text("Saved tags:", exact=True)).to_be_visible()
    page.keyboard.press("Escape")
    expect(host).to_have_count(0)
print("Tab stayed in the child sheet in both directions. Discard and Save returned focus to its trigger.")
