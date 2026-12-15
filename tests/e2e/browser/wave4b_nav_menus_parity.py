"""Playwright browser regressions for Wave 4-B (#108, #113 SideNav, #118, #119, #120 TabList, #173-#176)."""
import os
from urllib.parse import urljoin

from playwright.sync_api import expect, sync_playwright

site = os.environ.get("SITE_URL", "http://127.0.0.1:4173/").rstrip("/") + "/"


def wait_ready(page) -> None:
    page.wait_for_selector("#status[data-state='ready']", timeout=30000)


def goto_page(page, path: str) -> None:
    page.wait_for_timeout(120)
    page.goto(urljoin(site, path), wait_until="domcontentloaded", timeout=30000)
    wait_ready(page)


def set_mode(page, mode: str) -> None:
    page.evaluate(
        f"document.documentElement.dataset.mode = '{mode}';"
        "window.dispatchEvent(new Event('astryx-appearance-change'));"
    )
    page.wait_for_timeout(80)


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.environ.get("CHROMIUM") or None)
    context = browser.new_context(viewport={"width": 1280, "height": 900})
    page = context.new_page()
    stage = page.locator("#stage")

    # 1) TopNav & TopNavMegaMenu (#108, #118, #176): borderless 48px bar, 8px inset, 17px heading, Escape closes mega menu
    goto_page(page, "en/top-nav/")
    set_mode(page, "light")
    top_nav = stage.locator("[role=navigation]").first
    expect(top_nav).to_be_visible()
    top_nav_info = top_nav.evaluate(
        """el => {
            const cs = getComputedStyle(el);
            const r = el.getBoundingClientRect();
            const children = Array.from(el.children)
                .map(c => c.getBoundingClientRect())
                .filter(cr => cr.width > 0 && cr.height > 0);
            const minLeft = children.length ? Math.min(...children.map(cr => cr.left)) : r.left;
            return {
                height: Math.round(r.height),
                borderBottomWidth: parseFloat(cs.borderBottomWidth),
                leftInset: Math.round(minLeft - r.left),
                bg: cs.backgroundColor,
            };
        }"""
    )
    assert top_nav_info["borderBottomWidth"] == 0, f"TopNav must be borderless: {top_nav_info}"
    assert top_nav_info["leftInset"] == 8, f"TopNav must use 8px container padding: {top_nav_info}"
    assert 47 <= top_nav_info["height"] <= 50, f"TopNav height should be ~48px: {top_nav_info}"
    assert "0.8" in top_nav_info["bg"], f"Standalone TopNav must use translucent surface bg: {top_nav_info}"

    goto_page(page, "en/top-nav-mega-menu/")
    products_btn = stage.get_by_role("button", name="Products")
    expect(products_btn).to_be_visible()
    trigger_info = products_btn.evaluate(
        """el => {
            const cs = getComputedStyle(el);
            const r = el.getBoundingClientRect();
            return { height: Math.round(r.height), cursor: cs.cursor };
        }"""
    )
    assert trigger_info["height"] == 32, f"TopNavMegaMenu trigger must be 32px: {trigger_info}"
    assert trigger_info["cursor"] == "pointer", f"TopNavMegaMenu trigger must have cursor:pointer: {trigger_info}"
    products_btn.click()
    expect(page.get_by_text("What's New", exact=True)).to_be_visible()
    expect(page.locator("text=→").first).to_be_visible()
    page.keyboard.press("Escape")
    expect(page.get_by_text("What's New", exact=True)).to_be_hidden()

    # 2) TopNavMenu (#118, #176): 32px trigger, role="menu", Escape dismissal
    goto_page(page, "en/top-nav-menu/")
    menu_trigger = stage.locator("[role=button][aria-haspopup]").first
    expect(menu_trigger).to_be_visible()
    assert menu_trigger.evaluate("el => Math.round(el.getBoundingClientRect().height)") == 32
    menu_trigger.click()
    expect(page.locator("[role=menu]").first).to_be_visible()
    page.keyboard.press("Escape")
    expect(page.locator("[role=menu]")).to_have_count(0)

    # 3) TabList (#120, #176): 12px inline padding, semibold active / normal inactive, ArrowRight moves focus
    goto_page(page, "en/tab-list/")
    tab_buttons = stage.locator("[role=navigation] [role=button], [role=tablist] [role=tab]")
    assert tab_buttons.count() >= 3
    first_tab_style = tab_buttons.nth(0).evaluate(
        """el => {
            const cs = getComputedStyle(el);
            const r = el.getBoundingClientRect();
            const textEl = Array.from(el.querySelectorAll('span,div'))
                .find(n => Array.from(n.childNodes).some(c => c.nodeType === 3 && c.textContent.trim().length > 0)) || el;
            const tcs = getComputedStyle(textEl);
            const tr = textEl.getBoundingClientRect();
            return {
                leftInset: Math.round(tr.left - r.left),
                rightInset: Math.round(r.right - tr.right),
                cursor: cs.cursor,
                fontWeight: parseInt(tcs.fontWeight, 10),
                color: tcs.color,
            };
        }"""
    )
    assert 11 <= first_tab_style["leftInset"] <= 13 and 11 <= first_tab_style["rightInset"] <= 13, (
        f"TabList tabs must use 12px horizontal padding: {first_tab_style}"
    )
    assert first_tab_style["cursor"] == "pointer"
    assert first_tab_style["fontWeight"] >= 600, f"Active tab must be semibold: {first_tab_style}"
    second_tab_style = tab_buttons.nth(1).evaluate(
        """el => {
            const textEl = Array.from(el.querySelectorAll('span,div'))
                .find(n => Array.from(n.childNodes).some(c => c.nodeType === 3 && c.textContent.trim().length > 0)) || el;
            const tcs = getComputedStyle(textEl);
            return { fontWeight: parseInt(tcs.fontWeight, 10), color: tcs.color };
        }"""
    )
    assert second_tab_style["fontWeight"] <= 400, f"Inactive tab must be normal weight: {second_tab_style}"
    assert second_tab_style["color"] != first_tab_style["color"], (
        f"Active and inactive tab colors should differ: active={first_tab_style} inactive={second_tab_style}"
    )
    tab_buttons.nth(1).click()
    page.wait_for_timeout(120)
    page.keyboard.press("ArrowRight")
    expect(tab_buttons.nth(2)).to_be_focused()

    # 4) Outline (#119, #173): 2px pill sliding indicator, active semibold, 2px row gap, cursor:pointer
    goto_page(page, "en/outline/")
    outline_links = stage.locator("[role=navigation] [role=link]")
    active_outline = stage.locator("[role=navigation] [role=link][aria-current='location']").first
    expect(active_outline).to_be_visible()
    active_info = active_outline.evaluate(
        """el => {
            const cs = getComputedStyle(el);
            const textEl = Array.from(el.querySelectorAll('span,div'))
                .find(n => Array.from(n.childNodes).some(c => c.nodeType === 3 && c.textContent.trim().length > 0)) || el;
            const tcs = getComputedStyle(textEl);
            return {
                cursor: cs.cursor,
                fontWeight: parseInt(tcs.fontWeight, 10),
                color: tcs.color,
                textDecorationLine: tcs.textDecorationLine,
                borderRadius: parseFloat(cs.borderTopLeftRadius),
            };
        }"""
    )
    assert active_info["cursor"] == "pointer"
    assert active_info["fontWeight"] >= 600, f"Active outline item must be semibold: {active_info}"
    assert active_info["textDecorationLine"] == "none"
    assert active_info["borderRadius"] >= 8
    inactive_info = outline_links.nth(0).evaluate(
        """el => {
            const textEl = Array.from(el.querySelectorAll('span,div'))
                .find(n => Array.from(n.childNodes).some(c => c.nodeType === 3 && c.textContent.trim().length > 0)) || el;
            const tcs = getComputedStyle(textEl);
            return { fontWeight: parseInt(tcs.fontWeight, 10), color: tcs.color };
        }"""
    )
    assert inactive_info["fontWeight"] <= 400, f"Inactive outline item must be normal weight: {inactive_info}"
    assert inactive_info["color"] != active_info["color"], (
        f"Active and inactive outline colors must differ: active={active_info} inactive={inactive_info}"
    )
    row_gap = outline_links.evaluate_all(
        """els => Math.round(els[1].getBoundingClientRect().top - els[0].getBoundingClientRect().bottom)"""
    )
    assert row_gap == 2, f"Outline row gap must be 2px: {row_gap}"

    # 5) SideNav (#113, #118, #175): natural height, 8px container padding (244px item width), 600 section title, cursor:pointer
    goto_page(page, "en/side-nav/")
    side_nav = stage.get_by_role("navigation", name="Side navigation")
    expect(side_nav).to_be_visible()
    sn_info = side_nav.evaluate(
        """el => {
            const r = el.getBoundingClientRect();
            const btn = el.querySelector('[aria-label="Dashboard"]') || el.querySelector('[role=link], [role=button]');
            const br = btn ? btn.getBoundingClientRect() : null;
            return {
                width: Math.round(r.width),
                height: Math.round(r.height),
                itemLeftInset: br ? Math.round(br.left - r.left) : -1,
                itemWidth: br ? Math.round(br.width) : -1,
                cursor: btn ? getComputedStyle(btn).cursor : '',
            };
        }"""
    )
    assert sn_info["width"] == 260, f"SideNav expanded width should be 260px: {sn_info}"
    assert sn_info["height"] < 380, f"Standalone SideNav should use natural height (<380 inside 420px box): {sn_info}"
    assert sn_info["itemLeftInset"] == 8, f"SideNav must use 8px container padding: {sn_info}"
    assert sn_info["itemWidth"] == 244, f"SideNav item width should be 244px (260 - 16): {sn_info}"
    assert sn_info["cursor"] == "pointer", f"SideNav items must have cursor:pointer: {sn_info}"

    # 5b) SideNavHeading (#118, #174): separate 28x28 chevron trigger button with "{heading}, Open menu"
    goto_page(page, "en/side-nav-heading/")
    heading_menu_btn = stage.locator("[role=button][aria-haspopup]").first
    expect(heading_menu_btn).to_be_visible()
    hbtn_info = heading_menu_btn.evaluate(
        """el => {
            const r = el.getBoundingClientRect();
            return {
                w: Math.round(r.width),
                h: Math.round(r.height),
                label: el.getAttribute('aria-label') || '',
                cursor: getComputedStyle(el).cursor,
            };
        }"""
    )
    assert hbtn_info["w"] == 28 and hbtn_info["h"] == 28, f"SideNavHeading trigger must be 28x28: {hbtn_info}"
    assert "Open menu" in hbtn_info["label"], f"SideNavHeading trigger must announce Open menu: {hbtn_info}"
    assert hbtn_info["cursor"] == "pointer"

    # 6) Breadcrumbs (#173): auto-current semibold and cursor:pointer links
    goto_page(page, "en/breadcrumbs/")
    expect(stage.locator("[aria-current='page']").first).to_be_visible()
    crumb_link = stage.locator("[role=link]").first
    expect(crumb_link).to_be_visible()
    assert crumb_link.evaluate("el => getComputedStyle(el).cursor") == "pointer"

    # 7) Pagination (#173): active page has aria-current="page", dots have cursor:pointer
    goto_page(page, "en/pagination/")
    expect(stage.locator("[aria-current='page']").first).to_be_visible()
    dots = stage.locator("[role=radiogroup] [role=radio]")
    if dots.count() > 0:
        assert dots.first.evaluate("el => getComputedStyle(el).cursor") == "pointer"

    # 8) Stepper (#173): clickable steps have cursor:pointer and active step has aria-current="step"
    goto_page(page, "en/stepper/")
    step_btns = stage.locator("[role=list] [role=button]")
    if step_btns.count() > 0:
        assert step_btns.first.evaluate("el => getComputedStyle(el).cursor") == "pointer"
    expect(stage.locator("[aria-current='step']").first).to_be_visible()

    # 9) ContextMenu (#174): trigger wrapper has no accidental role="button" and opens menu on right-click
    goto_page(page, "en/context-menu/")
    assert stage.locator("[role=button]").count() == 0, "ContextMenu trigger must not expose role=button"
    target = stage.get_by_text("Long-press or right-click this area")
    target.click(button="right")
    expect(page.locator("[role=menu]").first).to_be_visible()
    assert page.locator("[role=menuitem]").first.evaluate("el => getComputedStyle(el).cursor") == "pointer"
    page.keyboard.press("Escape")
    expect(page.locator("[role=menu]")).to_have_count(0)

    # 10) DropdownMenu (#174): pointer cursor on items, dark mode contrast check
    goto_page(page, "en/dropdown-menu/")
    set_mode(page, "dark")
    dd_trigger = stage.locator("[role=button]").first
    dd_trigger.click()
    dd_menu = page.locator("[role=menu]").first
    expect(dd_menu).to_be_visible()
    item_info = dd_menu.locator("[role=menuitem]").first.evaluate(
        """el => {
            const cs = getComputedStyle(el);
            const textEl = Array.from(el.querySelectorAll('span,div'))
                .find(n => Array.from(n.childNodes).some(c => c.nodeType === 3 && c.textContent.trim().length > 0)) || el;
            return { cursor: cs.cursor, color: getComputedStyle(textEl).color };
        }"""
    )
    assert item_info["cursor"] == "pointer", f"DropdownMenuItem must have cursor:pointer: {item_info}"
    assert item_info["color"] not in ("rgb(0, 0, 0)", "rgb(17, 17, 17)"), (
        f"Dark mode DropdownMenuItem must not have black text: {item_info}"
    )
    page.keyboard.press("Escape")

    # 11) MobileNav (#175): opens drawer dialog and closes cleanly on Escape
    goto_page(page, "en/mobile-nav/")
    set_mode(page, "light")
    stage.get_by_role("button", name="Open Navigation").click()
    expect(page.locator("[role=dialog]").first).to_be_visible()
    page.keyboard.press("Escape")
    expect(page.locator("[role=dialog]")).to_have_count(0)

    # 12) NavIcon (#118): 32x32 badge with 20x20 inner icon
    goto_page(page, "en/nav-icon/")
    nav_icon_canvas = stage.locator("canvas, svg, img").first
    expect(nav_icon_canvas).to_be_visible()
    svg_rect = nav_icon_canvas.evaluate(
        "el => ({ w: Math.round(el.getBoundingClientRect().width), h: Math.round(el.getBoundingClientRect().height) })"
    )
    assert svg_rect["w"] == 20 and svg_rect["h"] == 20, f"NavIcon inner icon must be 20x20: {svg_rect}"

    # 13) Stage 2 [B-02]/[B-03]: SideNavHeading & TopNavHeading stay closed after Escape/replica close while hovered, and preserve trigger icons
    for slug in ("en/nav-heading-menu/", "en/top-nav-heading/"):
        goto_page(page, slug)
        trigger = stage.locator("[role=button][aria-haspopup]").first
        expect(trigger).to_be_visible()
        trigger.hover()
        trigger.click()
        expect(page.locator("[role=menu]").first).to_be_visible()
        # Keep pointer hovering over heading area, press Escape -> must NOT zombie-reopen after 300ms
        page.keyboard.press("Escape")
        expect(page.locator("[role=menu]")).to_have_count(0)
        page.wait_for_timeout(320)
        expect(page.locator("[role=menu]")).to_have_count(0)
        # Reopen and click replica close button -> must stay closed after 320ms
        page.mouse.move(5, 5)
        page.wait_for_timeout(50)
        trigger.click()
        expect(page.locator("[role=menu]").first).to_be_visible()
        replica = page.locator("[role=button][aria-label*='Close menu']").first
        expect(replica).to_be_visible()
        replica.click()
        expect(page.locator("[role=menu]")).to_have_count(0)
        page.wait_for_timeout(320)
        expect(page.locator("[role=menu]")).to_have_count(0)

    # 14) Stage 2 [B-04]: MoreMenu 32x32 open pressed overlay must NOT stretch wider than the trigger button
    goto_page(page, "en/more-menu/")
    more_btn = stage.locator("[role=button]").first
    expect(more_btn).to_be_visible()
    more_btn.click()
    expect(page.locator("[role=menu]").first).to_be_visible()
    overlay_widths = more_btn.evaluate(
        """btn => {
            const br = btn.getBoundingClientRect();
            const parent = btn.parentElement;
            const pr = parent ? parent.getBoundingClientRect() : br;
            const sibMax = parent ? Math.max(...Array.from(parent.children).map(c => c.getBoundingClientRect().width)) : br.width;
            return { btnW: Math.round(br.width), parentW: Math.round(pr.width), sibMax: Math.round(sibMax) };
        }"""
    )
    assert overlay_widths["parentW"] <= overlay_widths["btnW"] + 2, (
        f"MoreMenu trigger wrapper must not stretch beyond button width: {overlay_widths}"
    )
    assert overlay_widths["sibMax"] <= overlay_widths["btnW"] + 2, (
        f"MoreMenu open overlay must not exceed button width: {overlay_widths}"
    )
    page.keyboard.press("Escape")

    browser.close()
    print("Wave 4-B navigation & menus Playwright parity checks passed.")
