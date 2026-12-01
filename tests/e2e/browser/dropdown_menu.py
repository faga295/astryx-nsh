"""Exercise the published Dropdown Menu example in Chromium."""

import os
from urllib.parse import urljoin

from playwright.sync_api import expect, sync_playwright

site_url = os.environ.get("SITE_URL", "http://127.0.0.1:4173/").rstrip("/") + "/"

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.environ.get("CHROMIUM") or None)
    page = browser.new_page(viewport={"width": 1380, "height": 900})
    page.goto(urljoin(site_url, "en/dropdown-menu/"))
    stage = page.locator("#stage")
    trigger = stage.get_by_role("button", name="Project actions")
    back = stage.get_by_role("button", name="Back")
    refresh = stage.get_by_role("button", name="Refresh")
    menu = stage.get_by_role("menu")
    # The scrollable menu is inset inside the anchored popup's border and padding.
    popup = menu.locator('xpath=ancestor::*[@role="group"][1]')
    rename = stage.get_by_role("menuitem", name="Rename")
    duplicate = stage.get_by_role("menuitem", name="Duplicate")
    share = stage.get_by_role("menuitem", name="Share")
    archive = stage.get_by_role("menuitem", name="Archive", exact=True)

    expect(trigger).to_have_attribute("aria-expanded", "false", timeout=30000)
    expect(trigger).to_have_attribute("aria-haspopup", "true")
    trigger.focus()
    page.keyboard.press("ArrowUp")
    expect(trigger).to_have_attribute("aria-expanded", "true")
    expect(archive).to_be_focused()
    expect(duplicate).to_have_attribute("aria-disabled", "true")
    anchor_bounds = trigger.bounding_box()
    menu_bounds = popup.bounding_box()
    assert abs(menu_bounds["x"] - anchor_bounds["x"]) < 2
    assert abs(menu_bounds["y"] - anchor_bounds["y"] - anchor_bounds["height"] - 6) < 2

    page.keyboard.press("Home")
    expect(rename).to_be_focused()
    page.keyboard.press("ArrowDown")
    expect(share).to_be_focused()
    page.keyboard.press("End")
    expect(archive).to_be_focused()
    page.keyboard.press("ArrowDown")
    expect(rename).to_be_focused()
    page.keyboard.press("a")
    expect(archive).to_be_focused()
    page.keyboard.press("ArrowUp")
    checkbox = stage.get_by_role("menuitemcheckbox", name="Show archived")
    expect(checkbox).to_be_focused()
    expect(checkbox).to_have_attribute("aria-checked", "false")
    page.keyboard.press("Space")
    expect(checkbox).to_have_attribute("aria-checked", "true")
    expect(stage).to_contain_text("Showing all projects")
    expect(stage).to_contain_text("Actions: 0")

    page.keyboard.press("Escape")
    expect(menu).to_have_count(0)
    expect(trigger).to_be_focused()
    page.keyboard.press("Enter")
    expect(rename).to_be_focused()
    page.keyboard.press("ArrowDown")
    expect(share).to_be_focused()
    page.keyboard.press("ArrowRight")
    submenu = stage.get_by_test_id("share-menu")
    expect(submenu).to_have_attribute("role", "menu")
    copy_link = submenu.get_by_role("menuitem", name="Copy link")
    expect(copy_link).to_be_focused()
    page.keyboard.press("Enter")
    expect(menu).to_have_count(0)
    expect(trigger).to_be_focused()
    expect(stage).to_contain_text("Copy link")
    expect(stage).to_contain_text("Actions: 1")

    page.keyboard.press("Space")
    expect(rename).to_be_focused()
    page.keyboard.press("Tab")
    expect(menu).to_have_count(0)
    expect(refresh).to_be_focused()
    trigger.focus()
    page.keyboard.press("ArrowDown")
    expect(rename).to_be_focused()
    page.keyboard.press("Shift+Tab")
    expect(menu).to_have_count(0)
    expect(back).to_be_focused()

    trigger.click()
    expect(menu).to_be_visible()
    # Hit the actual disabled row, without Playwright's enabled precondition.
    disabled_bounds = duplicate.bounding_box()
    page.mouse.click(disabled_bounds["x"] + 4, disabled_bounds["y"] + 4)
    expect(menu).to_be_visible()
    expect(stage).to_contain_text("Actions: 1")
    refresh.click()
    expect(menu).to_have_count(0)
    expect(stage).to_contain_text("Refresh")
    expect(stage).to_contain_text("Actions: 2")

    more = stage.get_by_role("button", name="More actions")
    more.click()
    menu_bounds = popup.bounding_box()
    more_bounds = more.bounding_box()
    assert abs(menu_bounds["y"] + menu_bounds["height"] + 6 - more_bounds["y"]) < 2
    assert abs(menu_bounds["x"] + menu_bounds["width"] - more_bounds["x"] - more_bounds["width"]) < 2
    more.click()
    expect(menu).to_have_count(0)

    page.get_by_role("link", name="中文", exact=True).click()
    expect(page).to_have_url(urljoin(site_url, "dropdown-menu/"))
    expect(page.locator("#description")).to_contain_text("从按钮打开操作菜单")
    article = page.locator("#article")
    for props in ("DropdownMenuProps", "DropdownMenuItemProps", "DropdownMenuSubMenuProps"):
        expect(article).to_contain_text(props)
    declarations = page.request.get(urljoin(site_url, "samples/api.d.ts"))
    assert declarations.ok and "export interface DropdownMenuItemProps" in declarations.text()
    print("Dropdown Menu: anchoring, edge flip, keyboard, actions, ARIA and bilingual docs passed")
    browser.close()
