"""Playwright Chromium E2E regressions for Wave 6-A (#141, #142, #144, #146).

Exercises the built docs pages:
- CommentPin: sizes, grouped overflow/count/unread, highlight/disabled states, accessible labels.
- SelectableCardGroup: radio roving arrow keys, singleClearable Enter vs Space semantics, multiple checkboxes.
- InputClearButton: shared clear button inside TextInput and standalone, focus retention, 20px geometry.
- Theme provider: scoped light/dark/system modes, token overrides, nested mode=system behavior.
- Light/dark parity probes across all four pages.
"""

from __future__ import annotations

import http.server
import os
import socketserver
import sys
import threading
import time
from pathlib import Path
from typing import Any
from urllib.parse import unquote

from playwright.sync_api import expect, sync_playwright

REPO_ROOT = Path(__file__).resolve().parents[3]
DIST_DIR = REPO_ROOT / "dist"
sys.path.insert(0, str(REPO_ROOT / "scripts"))
import parity_check as pc  # noqa: E402


def make_handler(directory: Path) -> type[http.server.SimpleHTTPRequestHandler]:
    class QuietHandler(http.server.SimpleHTTPRequestHandler):
        def __init__(self, *args: Any, **kwargs: Any) -> None:
            super().__init__(*args, directory=str(directory), **kwargs)

        def log_message(self, format: str, *args: Any) -> None:
            pass

    return QuietHandler


def set_mode(page: Any, mode: str) -> None:
    page.evaluate(
        f"document.documentElement.dataset.mode = '{mode}';"
        "window.dispatchEvent(new Event('astryx-appearance-change'));"
    )
    time.sleep(0.10)


def goto_ready(page: Any, base_url: str, slug: str, locale: str = "en") -> None:
    prefix = "en/" if locale == "en" else ""
    page.goto(f"{base_url}/{prefix}{slug}/", wait_until="domcontentloaded", timeout=15000)
    page.wait_for_selector("#status[data-state='ready']", timeout=15000)
    time.sleep(0.12)


def assert_clean_probe(page: Any, slug: str, mode: str) -> None:
    probe = page.evaluate(pc.PROBE_JS)
    assert not probe["noPointer"], f"{slug} {mode} noPointer: {probe['noPointer']}"
    assert not probe["focusableOptions"], f"{slug} {mode} focusableOptions: {probe['focusableOptions']}"
    assert not probe["darkBlackText"], f"{slug} {mode} darkBlackText: {probe['darkBlackText']}"
    assert not probe["errText"], f"{slug} {mode} error: {probe['errText']}"
    assert probe["statusState"] != "failed", f"{slug} {mode} failed stage"


def main() -> int:
    if not DIST_DIR.is_dir():
        raise SystemExit(f"dist directory missing at {DIST_DIR}; run `./scripts/site` first.")

    httpd = socketserver.ThreadingTCPServer(("127.0.0.1", 0), make_handler(DIST_DIR))
    port = httpd.server_address[1]
    thread = threading.Thread(target=httpd.serve_forever, daemon=True)
    thread.start()
    base_url = f"http://127.0.0.1:{port}"

    try:
        with sync_playwright() as pw:
            browser = pw.chromium.launch(executable_path=os.environ.get("CHROMIUM") or None)
            ctx = browser.new_context(viewport={"width": 1280, "height": 1400})
            page = ctx.new_page()

            # 0. Light/dark probes on all four pages.
            for slug in ("comment-pin", "selectable-card-group", "input-clear-button", "theme-provider"):
                goto_ready(page, base_url, slug)
                set_mode(page, "light")
                assert_clean_probe(page, slug, "light")
                set_mode(page, "dark")
                assert_clean_probe(page, slug, "dark")
            set_mode(page, "light")

            # 1. CommentPin: geometry, grouped overflow/count, states and click activation.
            goto_ready(page, base_url, "comment-pin")
            set_mode(page, "light")
            stage = page.locator("#stage")
            pins = stage.locator('[role="button"][aria-label^="Open comment from Ada Lovelace"]')
            assert pins.count() == 3, f"expected 3 single pins, got {pins.count()}"
            heights = [pins.nth(i).bounding_box()["height"] for i in range(3)]
            assert [round(h) for h in heights] == [28, 32, 36], f"pin heights expected 28/32/36, got {heights}"
            for i in range(3):
                assert pins.nth(i).evaluate("el => getComputedStyle(el).cursor") == "pointer"

            grouped = stage.locator('[role="button"][aria-label^="Open 6 grouped annotations"]')
            expect(grouped).to_be_visible()
            group_box = grouped.bounding_box()
            assert group_box and group_box["width"] > 90, f"grouped pin too narrow: {group_box}"
            grouped_text = grouped.inner_text()
            assert "6" in grouped_text, f"grouped pin must show exact thread count 6: {grouped_text!r}"

            disabled = stage.locator('[role="button"][aria-label="Pending comment anchor"]')
            expect(disabled).to_be_visible()
            expect(disabled).to_have_attribute("tabindex", "0")
            assert disabled.evaluate("el => getComputedStyle(el).cursor") == "default"
            assert disabled.evaluate("el => getComputedStyle(el).opacity") == "0.5"
            assert "Disabled" in (disabled.get_attribute("aria-description") or "")
            disabled.click(force=True)
            time.sleep(0.1)

            # Clicking the first single pin toggles its highlighted 2px accent ring.
            first = pins.nth(0)
            before_shadow = first.evaluate("el => getComputedStyle(el).boxShadow")
            first.click()
            page.wait_for_timeout(120)
            after_shadow = first.evaluate("el => getComputedStyle(el).boxShadow")
            assert after_shadow != before_shadow, "highlighted pin must draw a 2px accent ring"
            assert first.evaluate("el => getComputedStyle(el).transitionDuration") not in ("0s", "")

            # Dark contrast: popover surface switches to token surface and text stays readable.
            page.mouse.move(8, 8)
            page.wait_for_timeout(180)
            set_mode(page, "dark")
            page.wait_for_timeout(180)
            dark_bg = first.evaluate("el => getComputedStyle(el).backgroundColor")
            assert dark_bg == "rgb(38, 38, 38)", f"dark CommentPin surface expected rgb(38,38,38), got {dark_bg}"
            assert_clean_probe(page, "comment-pin", "dark")

            # 2. SelectableCardGroup: radio roving arrows, clearable Enter vs Space, multi checkboxes.
            goto_ready(page, base_url, "selectable-card-group")
            set_mode(page, "light")
            stage = page.locator("#stage")
            expect(stage.locator('[role="radiogroup"][aria-label="Plan"]')).to_be_visible()
            expect(stage.locator('[role="radiogroup"][aria-label="Appearance"]')).to_be_visible()
            expect(stage.locator('[role="group"][aria-label="Add-ons"]')).to_be_visible()

            basic = stage.locator('[role="radio"][aria-label="Basic"]')
            pro = stage.locator('[role="radio"][aria-label="Pro"]')
            team = stage.locator('[role="radio"][aria-label="Team"]')
            expect(pro).to_have_attribute("aria-checked", "true")
            # Single-choice group is one Tab stop: only the selected radio is tabbable.
            tab_indexes = [basic.get_attribute("tabindex"), pro.get_attribute("tabindex"), team.get_attribute("tabindex")]
            assert tab_indexes.count("0") == 1, f"radio group must have a single tab stop: {tab_indexes}"

            stage.get_by_text("Basic", exact=True).click()
            expect(basic).to_have_attribute("aria-checked", "true")
            expect(pro).to_have_attribute("aria-checked", "false")
            page.keyboard.press("ArrowRight")
            expect(pro).to_have_attribute("aria-checked", "true")
            page.keyboard.press("ArrowDown")
            expect(team).to_have_attribute("aria-checked", "true")

            dark_card = stage.locator('[role="radio"][aria-label="Dark"]')
            light_card = stage.locator('[role="radio"][aria-label="Light"]')
            expect(dark_card).to_have_attribute("aria-checked", "false")
            stage.get_by_text("Dark appearance", exact=True).click()
            expect(dark_card).to_have_attribute("aria-checked", "true")
            # Enter never clears a singleClearable choice.
            page.keyboard.press("Enter")
            page.wait_for_timeout(120)
            expect(dark_card).to_have_attribute("aria-checked", "true")
            # Space clears it.
            page.keyboard.press("Space")
            page.wait_for_timeout(120)
            expect(dark_card).to_have_attribute("aria-checked", "false")
            expect(light_card).to_have_attribute("aria-checked", "false")

            storage = stage.locator('[role="checkbox"][aria-label="Extra storage"]')
            support = stage.locator('[role="checkbox"][aria-label="Priority support"]')
            backups = stage.locator('[role="checkbox"][aria-label="Daily backups"]')
            expect(backups).to_have_attribute("aria-checked", "true")
            stage.get_by_text("100 GB more space", exact=True).click()
            expect(storage).to_have_attribute("aria-checked", "true")
            expect(backups).to_have_attribute("aria-checked", "true")
            stage.get_by_text("Kept for 30 days", exact=True).click()
            expect(backups).to_have_attribute("aria-checked", "false")
            expect(storage).to_have_attribute("aria-checked", "true")
            # Multiple mode: each checkbox is its own Tab stop.
            multi_tabs = [
                storage.get_attribute("tabindex"),
                support.get_attribute("tabindex"),
                backups.get_attribute("tabindex"),
            ]
            assert all(t == "0" for t in multi_tabs), f"multiple group checkboxes need own tab stops: {multi_tabs}"
            assert_clean_probe(page, "selectable-card-group", "dark")

            # 3. InputClearButton: shared clear inside TextInput, standalone 20px button, focus retention.
            goto_ready(page, base_url, "input-clear-button")
            set_mode(page, "light")
            stage = page.locator("#stage")
            input_el = stage.locator("input").first
            expect(input_el).to_have_value("Design review")
            clear_in_text = stage.get_by_role("button", name="Clear Search projects")
            expect(clear_in_text).to_be_visible()
            box = clear_in_text.bounding_box()
            assert box and round(box["width"]) == 20 and round(box["height"]) == 20, f"clear button must be 20x20: {box}"
            assert clear_in_text.evaluate("el => getComputedStyle(el).cursor") == "pointer"
            input_el.click()
            clear_in_text.click()
            page.wait_for_timeout(120)
            expect(input_el).to_have_value("")
            assert page.evaluate("() => document.activeElement?.tagName === 'INPUT'"), (
                "clicking TextInput clear button must keep/restore focus in the input"
            )
            input_el.fill("budget")
            page.wait_for_timeout(80)
            standalone = stage.get_by_role("button", name="Clear search results")
            expect(standalone).to_be_visible()
            standalone_box = standalone.bounding_box()
            assert standalone_box and round(standalone_box["width"]) == 20 and round(standalone_box["height"]) == 20
            standalone.click()
            page.wait_for_timeout(120)
            expect(input_el).to_have_value("")
            expect(stage).to_contain_text("Clear activations: 1")
            assert page.evaluate("() => document.activeElement?.tagName === 'INPUT'"), (
                "standalone InputClearButton must not steal focus from the active field"
            )
            set_mode(page, "dark")
            page.wait_for_timeout(160)
            icon_src = unquote(standalone.locator("img").first.get_attribute("src") or "")
            assert 'stroke="#9e9e9e"' in icon_src, f"dark clear icon must use secondary foreground #9e9e9e: {icon_src[-200:]}"
            assert_clean_probe(page, "input-clear-button", "dark")

            # 4. Theme provider: scoped modes, tokens, radius override, and nested system restore.
            goto_ready(page, base_url, "theme-provider")
            set_mode(page, "light")
            stage = page.locator("#stage")
            cards = stage.locator("div").evaluate_all(
                """els => {
                  const results = [];
                  for (const el of els) {
                    const r = el.getBoundingClientRect();
                    const cs = getComputedStyle(el);
                    if (Math.abs(r.width - 220) <= 2 && (cs.borderTopLeftRadius === '16px' || cs.borderBottomLeftRadius === '16px')) {
                      results.push({
                        bg: cs.backgroundColor,
                        radius: cs.borderTopLeftRadius,
                        text: (el.innerText || '').trim().split('\\n')[0],
                        boxShadow: cs.boxShadow,
                      });
                    }
                  }
                  return results;
                }"""
            )
            by_text = {c["text"]: c for c in cards}
            assert "Light scope" in by_text, f"missing Light scope card: {cards}"
            assert "Dark scope" in by_text, f"missing Dark scope card: {cards}"
            assert "System scope" in by_text, f"missing System scope card: {cards}"
            assert by_text["Light scope"]["bg"] == "rgb(255, 255, 255)", by_text
            assert by_text["Dark scope"]["bg"] == "rgb(16, 35, 59)", by_text
            assert by_text["System scope"]["bg"] == "rgb(255, 255, 255)", by_text
            assert all(c["radius"] == "16px" for c in cards), cards

            # Accent override reaches primary buttons inside each scope.
            accents = stage.locator('[role="button"][aria-label="Primary action"]').evaluate_all(
                "els => els.map(el => getComputedStyle(el).backgroundColor)"
            )
            assert accents.count("rgb(0, 119, 182)") == 2, f"light/system accent expected rgb(0,119,182), got {accents}"
            assert accents.count("rgb(72, 202, 228)") == 1, f"dark accent expected rgb(72,202,228), got {accents}"

            # Switching the page appearance moves the system scope to the dark pair.
            set_mode(page, "dark")
            system_bg = stage.evaluate(
                """() => {
                  const cards = Array.from(document.querySelectorAll('#stage div'));
                  const found = cards.find(el => (el.innerText || '').startsWith('System scope')
                    && Math.abs(el.getBoundingClientRect().width - 220) <= 2
                    && getComputedStyle(el).borderTopLeftRadius === '16px');
                  return found ? getComputedStyle(found).backgroundColor : null;
                }"""
            )
            assert system_bg == "rgb(16, 35, 59)", f"system scope must follow page dark mode, got {system_bg}"
            assert_clean_probe(page, "theme-provider", "dark")

            # 5. Chinese routes and navigation group membership for the new pages.
            for slug, group in (
                ("comment-pin", None),
                ("selectable-card-group", "Card"),
                ("input-clear-button", "Field"),
                ("theme-provider", "Utilities"),
            ):
                goto_ready(page, base_url, slug, locale="zh")
                expect(page.locator("main > h1")).to_be_visible()
                if group:
                    page.goto(f"{base_url}/{slug}/")
                    page.wait_for_selector("#status[data-state='ready']", timeout=15000)
                    current_group = page.evaluate(
                        "() => document.querySelector('details.nav-group[data-contains-current=\"true\"]')?.dataset.groupId ?? null"
                    )
                    expected = {"Card": "card", "Field": "field", "Utilities": "utilities"}[group]
                    assert current_group == expected, f"{slug} should sit in {group} group, got {current_group}"

            browser.close()
    finally:
        httpd.shutdown()

    print("Wave 6-A Chromium E2E passed.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
