"""Exercise the served static files with Chromium. Run after scripts/site."""
import os
import re
from pathlib import Path
from urllib.parse import urljoin
from playwright.sync_api import expect, sync_playwright

site_url = os.environ.get("SITE_URL", "http://127.0.0.1:4173/").rstrip("/") + "/"


def click_backdrop(page, modal):
    bounds = modal.bounding_box()
    x = max(bounds["x"], 0) + 4
    y = max(bounds["y"], 0) + 4
    assert modal.evaluate(
        "(dialog, { x, y }) => dialog.contains(document.elementFromPoint(x, y))",
        {"x": x, "y": y},
    ), "The click must land within the modal layer"
    page.mouse.click(x, y)


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.environ.get("CHROMIUM") or None)
    page = browser.new_page(viewport={"width": 1380, "height": 900})
    page.goto(site_url)
    source, stage = page.locator("#source"), page.locator("#stage")
    run, reset, error = (page.locator("#" + id_) for id_ in ("run", "reset", "error"))
    add = stage.get_by_role("button", name="Add")
    expect(add).to_be_visible(timeout=30000)
    initial = source.input_value()
    edited = initial.replace("count() + 1", "count() + 2")
    assert edited != initial
    source.fill(edited)
    run.click()
    expect(run).to_be_enabled()
    add.click()
    add.click()
    expect(stage).to_contain_text("Count: 4")
    broken = edited + "\nconst = ;"
    source.fill(broken)
    run.click()
    expect(error).to_contain_text("Unexpected token")
    expect(source).to_have_value(broken)
    source.fill(edited)
    run.click()
    expect(error).to_be_hidden()
    add.click()
    expect(stage).to_contain_text("Count: 2")
    reset.click()
    expect(source).to_have_value(initial)
    add.click()
    expect(stage).to_contain_text("Count: 1")
    print("Button: +2 twice = 4, retained syntax error, repaired = 2, reset = 1")
    source.fill(edited)
    page.get_by_role("link", name="English", exact=True).click()
    expect(page).to_have_url(urljoin(site_url, "en/"))
    expect(page).to_have_title("Button · Astryx NSH")
    expect(source).to_have_value(edited)
    expect(page.locator("#article")).to_contain_text("ButtonProps")
    page.get_by_role("link", name="Open in Playground").click()
    expect(source).to_have_value(initial)
    expect(add).to_be_visible()
    page.locator("#nav").get_by_role("link", name="Playground").click()
    expect(stage).to_contain_text("Hello, Astryx.")
    picker = page.get_by_role("combobox", name="Example")
    expect(picker).to_have_value("Blank")
    picker.select_option("Button")
    expect(source).to_have_value(initial)
    expect(add).to_be_visible()
    source.fill(edited)
    picker.select_option("Checkbox")
    expect(stage.get_by_role("checkbox", name="Notifications")).to_be_visible()
    picker.select_option("Button")
    expect(source).to_have_value(edited)
    expect(add).to_be_visible()
    add.click()
    expect(stage).to_contain_text("Count: 2")
    page.reload()
    expect(picker).to_have_value("Button")
    expect(add).to_be_visible()
    source.fill(edited)
    page.get_by_role("link", name="中文", exact=True).click()
    expect(page).to_have_url(urljoin(site_url, "playground/?sample=Button"))
    expect(source).to_have_value(edited)
    expect(page.get_by_role("combobox", name="示例")).to_have_value("Button")
    page.get_by_role("link", name="English", exact=True).click()
    expect(page).to_have_url(urljoin(site_url, "en/playground/?sample=Button"))
    expect(source).to_have_value(edited)
    print("Playground example selector, direct example URL, and draft on language or sample switch passed")

    page.locator("#nav").get_by_role("link", name="Checkbox").click()
    checkbox = stage.get_by_role("checkbox", name="Notifications")
    checkbox.focus()
    page.keyboard.press("Space")
    expect(checkbox).to_be_checked()
    expect(stage).to_contain_text("On")
    mixed = stage.get_by_role("checkbox", name="Select all files")
    expect(mixed).to_have_attribute("aria-checked", "mixed")
    assert mixed.bounding_box()["height"] == 28
    assert checkbox.bounding_box()["height"] == 32
    mixed.get_by_text("Select all files", exact=True).click()
    expect(mixed).to_be_checked()
    expect(stage.get_by_role("checkbox", name="Required by your organization")).to_be_disabled()

    page.locator("#nav").get_by_role("link", name="Dialog").click()
    opener = stage.get_by_role("button", name="Settings")
    opener.focus()
    page.keyboard.press("Enter")
    modal = page.get_by_role("dialog", name="Preferences")
    expect(modal).to_be_visible()
    option = modal.get_by_role("checkbox", name="Notifications")
    option.focus()
    page.keyboard.press("Shift+Tab")
    expect(modal.get_by_role("button", name="Save")).to_be_focused()
    page.keyboard.press("Tab")
    expect(option).to_be_focused()
    page.keyboard.press("Space")
    expect(option).to_be_checked()
    modal.get_by_role("button", name="Save").click()
    expect(modal).to_have_count(0)
    expect(stage).to_contain_text("Notifications on")
    expect(opener).to_be_focused()
    page.keyboard.press("Enter")
    expect(modal).to_be_visible()
    option.click()
    page.keyboard.press("Escape")
    expect(opener).to_be_focused()
    expect(stage).to_contain_text("Notifications on")
    opener.click()
    expect(modal).to_be_visible()
    click_backdrop(page, modal)
    expect(modal).to_have_count(0)

    dialog_source = source.input_value()
    assert "open={open()}" in dialog_source and '<Button label="Save"' in dialog_source
    tall_dialog = dialog_source.replace('label="Settings"', 'label="Review settings"').replace(
        "open={open()}", "open={open()} dismissOnBackdrop={false}"
    ).replace(
        '<Button label="Save"',
        '<View class="h-80"><Text>Preference details</Text></View>\n        <Button label="Save"',
    )
    page.set_viewport_size({"width": 640, "height": 380})
    source.fill(tall_dialog)
    run.click()
    reviewer = stage.get_by_role("button", name="Review settings")
    expect(reviewer).to_be_visible()
    reviewer.focus()
    page.keyboard.press("Enter")
    expect(modal).to_be_visible()
    heading = modal.get_by_text("Preferences", exact=True)
    title_top = heading.bounding_box()["y"] - modal.bounding_box()["y"]
    click_backdrop(page, modal)
    expect(modal).to_be_visible()
    option.click()
    expect(modal).to_be_visible()
    save_at_end = modal.get_by_role("button", name="Save")
    save_at_end.scroll_into_view_if_needed()
    expect(save_at_end).to_be_in_viewport()
    assert heading.bounding_box()["y"] - modal.bounding_box()["y"] == title_top
    save_at_end.click()
    expect(modal).to_have_count(0)
    expect(reviewer).to_be_focused()
    page.keyboard.press("Enter")
    expect(modal).to_be_visible()
    page.keyboard.press("Escape")
    expect(modal).to_have_count(0)
    expect(reviewer).to_be_focused()
    page.set_viewport_size({"width": 1380, "height": 900})
    print("Checkbox, Dialog, Save, Escape, focus return, bilingual docs and blank entry passed")

    page.locator("#nav").get_by_role("link", name="Button").click()
    expect(add).to_be_visible()
    expect(add).to_have_css("background-color", "rgb(27, 27, 27)")
    more = stage.get_by_role("button", name="More actions")
    destructive = stage.get_by_role("button", name="Delete")
    disabled = stage.get_by_role("button", name="Unavailable")
    expect(disabled).to_be_disabled()
    assert more.bounding_box()["width"] == more.bounding_box()["height"] == 32
    expect(more).to_have_css("background-color", "rgba(0, 0, 0, 0)")
    more.hover()
    expect(more).to_have_css("background-color", "rgba(0, 0, 0, 0.05)")
    page.mouse.down()
    expect(more).to_have_css("background-color", "rgba(0, 0, 0, 0.1)")
    page.mouse.up()
    expect(destructive).to_have_css("background-color", "rgb(255, 196, 190)")
    expect(destructive.get_by_text("Delete", exact=True)).to_have_css("color", "rgb(118, 0, 12)")
    add.focus()
    page.keyboard.press("Tab")
    expect(more).to_be_focused()
    page.keyboard.press("Tab")
    expect(destructive).to_be_focused()
    expect(destructive).to_have_css("outline-color", "rgb(201, 48, 58)")

    save = stage.get_by_role("button", name="Save", exact=True)
    save.focus()
    width = save.bounding_box()["width"]
    page.keyboard.press("Enter")
    expect(save).to_have_attribute("aria-busy", "true")
    expect(stage.locator("[aria-live=polite]")).to_have_text(re.compile("^(Loading|正在加载)$"))
    expect(save).to_be_focused()
    assert save.bounding_box()["width"] == width
    page.keyboard.press("Space")
    expect(stage).to_contain_text("Saves: 1")
    expect(save).not_to_have_attribute("aria-busy", "true")
    page.keyboard.press("Enter")
    expect(stage).to_contain_text("Saves: 2")

    restart = stage.get_by_role("button", name="Restart request")
    restart.focus()
    page.keyboard.press("Enter")
    expect(restart).to_have_attribute("aria-busy", "true")
    expect(restart).to_be_focused()
    page.keyboard.press("Space")
    expect(stage).to_contain_text("Requests: 2")
    restart.click()
    expect(stage).to_contain_text("Requests: 3")
    stage.get_by_role("button", name="Finish request").click()
    expect(restart).not_to_have_attribute("aria-busy", "true")

    archive = stage.get_by_role("button", name="Archive three selected items")
    expect(archive).to_contain_text("↓")
    expect(archive).to_contain_text("Archive")
    expect(archive).to_contain_text("3")
    invitation = "Send invitations to all reviewers"
    narrow = stage.get_by_role("button", name=invitation)
    expect(narrow).to_have_css("width", "144px")
    assert narrow.evaluate("button => button.scrollWidth <= button.clientWidth"), (
        "The label must fit within the button"
    )
    expect(narrow).to_have_text(re.compile("…$"))
    full_label = stage.get_by_text(invitation, exact=True)
    expect(full_label).to_be_hidden()
    archive.focus()
    page.keyboard.press("Tab")
    expect(narrow).to_be_focused()
    expect(full_label).to_be_visible()
    page.keyboard.press("Escape")
    expect(full_label).to_be_hidden()

    link = stage.get_by_role("link", name="View documentation")
    expect(link).to_have_attribute("href", "/guide")
    link.click()
    expect(stage).to_contain_text("Open: /guide")
    linked_save = initial.replace(
        "onClick={() => destination.set(guidePath)}",
        "onClick={save} isLoading={saving()}",
    )
    assert linked_save != initial
    source.fill(linked_save)
    run.click()
    expect(link).to_have_attribute("href", "/guide")
    narrow.focus()
    page.keyboard.press("Tab")
    expect(link).to_be_focused()
    page.keyboard.press("Enter")
    expect(link).to_have_attribute("aria-busy", "true")
    expect(link).to_be_focused()
    assert link.get_attribute("href") is None
    page.keyboard.press("Space")
    expect(stage).to_contain_text("Saves: 1")
    expect(link).to_have_attribute("href", "/guide")
    expect(link).to_be_focused()

    disabled_restart = initial.replace('label="Restart request"', 'label="Restart until disabled"').replace(
        "isLoading={requesting()}", "isLoading={requesting()} isDisabled={requesting()}"
    )
    assert disabled_restart != initial
    source.fill(disabled_restart)
    run.click()
    disabled_when_busy = stage.get_by_role("button", name="Restart until disabled")
    expect(disabled_when_busy).to_be_enabled()
    disabled_when_busy.click()
    expect(disabled_when_busy).to_be_disabled()
    expect(disabled_when_busy).to_have_attribute("aria-busy", "true")
    restart_box = disabled_when_busy.bounding_box()
    page.mouse.click(restart_box["x"] + 4, restart_box["y"] + 4)
    expect(stage).to_contain_text("Requests: 1")
    reset.click()
    print("Button hover/press, palette, focus, loading, slots, truncation and link passed")

    page.locator("#tools").get_by_role("button", name="Dark").click()
    expect(add).to_have_css("background-color", "rgb(241, 241, 241)")
    expect(destructive).to_have_css("background-color", "rgba(255, 152, 144, 0.24)")
    theme_sample = Path(__file__).resolve().parents[1] / "examples" / "theme" / "App.tsx"
    source.fill(theme_sample.read_text())
    run.click()
    accent = stage.get_by_role("button", name="Accent")
    stage.get_by_text("Apply brand", exact=True).click()
    expect(accent).to_have_css("background-color", "rgb(187, 217, 169)")
    page.locator("#tools").get_by_role("button", name="Light").click()
    expect(accent).to_have_css("background-color", "rgb(53, 85, 56)")
    stage.get_by_text("Restore Neutral", exact=True).click()
    expect(accent).to_have_css("background-color", "rgb(27, 27, 27)")
    print("Light/dark and root token override passed, including nsh/base import")

    page.goto(urljoin(site_url, "index.html?lang=en&page=Checkbox"))
    expect(page).to_have_url(urljoin(site_url, "en/checkbox/"))
    expect(stage.get_by_role("checkbox", name="Notifications")).to_be_visible()
    page.goto(urljoin(site_url, "playground/index.html?lang=en&sample=Theme"))
    expect(page).to_have_url(urljoin(site_url, "en/playground/?sample=Theme"))
    expect(picker).to_have_value("Theme")
    expect(stage.get_by_role("button", name="Accent")).to_be_visible()

    focus_sample = Path(__file__).resolve().parent / "fixtures" / "ButtonFocusRepro.tsx"
    for role, label in [("link", "测试：带 href"), ("button", "对照：不带 href")]:
        source.fill(focus_sample.read_text())
        run.click()
        trigger = stage.get_by_role(role, name=label, exact=True)
        target = stage.get_by_role("textbox", name="目标输入框")
        expect(trigger).to_be_visible()
        target.focus()
        page.keyboard.press("Shift+Tab")
        if role == "link":
            page.keyboard.press("Shift+Tab")
        expect(trigger).to_be_focused()
        page.keyboard.press("Enter")
        expect(trigger).to_have_attribute("aria-busy", "true")
        # Let deferred focus restoration run before checking the app's chosen target.
        page.evaluate("() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))")
        expect(target).to_be_focused()
        page.keyboard.type("abc")
        expect(target).to_have_value("abc")
        expect(trigger).not_to_have_attribute("aria-busy", "true", timeout=7000)
        expect(target).to_be_focused()
    print("Button loading preserves explicit focus transfer with and without href")

    static_page = browser.new_page(java_script_enabled=False, viewport={"width": 320, "height": 740})
    static_page.goto(urljoin(site_url, "en/dialog/index.html"))
    expect(static_page.get_by_role("heading", name="Dialog", exact=True)).to_be_visible()
    expect(static_page.locator("#article")).to_contain_text("DialogProps")
    expect(static_page.locator("header")).to_have_css("display", "flex")
    assert static_page.locator("html").evaluate("root => root.scrollWidth") == 320
    print("Legacy links, nested index.html, static docs without JavaScript, and 320px layout passed")

    page.goto(urljoin(site_url, "en/text/"))
    summary = "The agent reviewed the workspace, updated three files, and ran the checks. 它已完成检查。"
    text = stage.locator('[data-testid="summary"]')
    expand = stage.get_by_role("button", name="Show all lines")
    bold = stage.get_by_role("button", name="Toggle bold total")
    expect(expand).to_be_visible(timeout=30000)
    snapshot = stage.aria_snapshot()
    assert summary in snapshot and "…" not in snapshot
    assert "…" in text.inner_text()
    clamped_height = text.bounding_box()["height"]
    heading_size = stage.get_by_text("Workspace activity", exact=True).evaluate(
        "element => parseFloat(getComputedStyle(element).fontSize)"
    )
    supporting_size = stage.get_by_text("Session summary", exact=True).evaluate(
        "element => parseFloat(getComputedStyle(element).fontSize)"
    )
    assert heading_size > supporting_size
    expect(page.locator("#article")).to_contain_text("TextProps")
    expand.focus()
    page.keyboard.press("Tab")
    expect(bold).to_be_focused()
    page.keyboard.press("Shift+Tab")
    expect(expand).to_be_focused()
    page.keyboard.press("Enter")
    collapse = stage.get_by_role("button", name="Show fewer lines")
    expect(collapse).to_be_focused()
    assert text.bounding_box()["height"] > clamped_height
    page.keyboard.press("Enter")
    expect(expand).to_be_focused()
    assert text.bounding_box()["height"] == clamped_height
    page.get_by_role("link", name="中文", exact=True).click()
    expect(page).to_have_url(urljoin(site_url, "text/"))
    expect(page.locator("#description")).to_contain_text("辅助技术仍可读取完整文字")
    page.get_by_role("link", name="在 Playground 中打开").click()
    expect(page.get_by_role("combobox", name="示例")).to_have_value("Text")
    expect(expand).to_be_visible(timeout=30000)
    print("Text clamping, accessible content, keyboard focus and bilingual Playground passed")
    browser.close()
