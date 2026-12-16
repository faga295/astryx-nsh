"""Playwright Chromium E2E regressions for Wave 7: ListInput and SnapPaging.

Exercises the built documentation pages: ListInput add/edit/commit/Escape
cancel/reorder/remove/focus/validation/maxItems/empty states and SnapPaging
view/item paging, button navigation, touch flick paging, and light/dark parity.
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


def touch_drag(page: Any, x1: float, y1: float, x2: float, y2: float, steps: int = 12, hold: float = 0.012) -> None:
    client = page.context.new_cdp_session(page)
    client.send(
        "Input.dispatchTouchEvent",
        {"type": "touchStart", "touchPoints": [{"x": x1, "y": y1, "id": 1}]},
    )
    for step in range(1, steps + 1):
        time.sleep(hold)
        t = step / steps
        client.send(
            "Input.dispatchTouchEvent",
            {
                "type": "touchMove",
                "touchPoints": [{"x": x1 + (x2 - x1) * t, "y": y1 + (y2 - y1) * t, "id": 1}],
            },
        )
    client.send("Input.dispatchTouchEvent", {"type": "touchEnd", "touchPoints": []})
    client.detach()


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
            ctx = browser.new_context(
                viewport={"width": 1280, "height": 1200},
                has_touch=True,
            )
            page = ctx.new_page()
            page_errors: list[str] = []
            page.on("pageerror", lambda err: page_errors.append(str(err)))

            # -----------------------------------------------------------------
            # Navigation: both catalog entries are linked, SnapPaging in Utilities
            # -----------------------------------------------------------------
            goto_ready(page, base_url, "list-input")
            nav_html = page.locator("#nav-panel").inner_html()
            assert "list-input/" in nav_html, "missing sidebar link for list-input"
            assert "snap-paging/" in nav_html, "missing sidebar link for snap-paging"

            # -------------------------------------------------------------
            # ListInput: light/dark probes, add/edit/commit/Escape/reorder/
            # remove/focus/validation/maxItems/empty state
            # -------------------------------------------------------------
            for mode in ("light", "dark"):
                goto_ready(page, base_url, "list-input")
                set_mode(page, mode)
                assert_clean_probe(page, "list-input", mode)
            goto_ready(page, base_url, "list-input")
            set_mode(page, "light")
            stage = page.locator("#stage")
            expect(stage).to_contain_text("Count: 2 · No changes yet")

            name1 = stage.get_by_role("textbox", name="Name · guest 1", exact=True)
            name2 = stage.get_by_role("textbox", name="Name · guest 2", exact=True)
            expect(name1).to_have_value("Ada Lovelace")
            expect(name2).to_have_value("Grace Hopper")

            stage.get_by_role("button", name="Add guest").click()
            expect(stage).to_contain_text("Count: 3")
            name3 = stage.get_by_role("textbox", name="Name · guest 3", exact=True)
            email3 = stage.get_by_role("textbox", name="Email · guest 3", exact=True)
            expect(name3).to_be_visible()
            expect(stage.get_by_text("Every guest needs a name.")).to_be_visible()
            expect(stage.get_by_text("Name is required.")).to_be_visible()
            # New record's first field receives focus.
            page.wait_for_function(
                "() => document.activeElement?.getAttribute('aria-label') === 'Name · guest 3'",
                timeout=4000,
            )

            name3.fill("Lin")
            expect(name3).to_have_value("Lin")
            expect(stage).to_contain_text("Count: 3")
            expect(stage).to_contain_text("Updated guest-3.name")
            page.wait_for_timeout(150)

            # Enter commits and moves focus to the next field in the row.
            name3.press("Enter")
            page.wait_for_function(
                "() => document.activeElement?.getAttribute('aria-label') === 'Email · guest 3'",
                timeout=4000,
            )
            assert name3.input_value() == "Lin"

            # Escape cancels the current edit and restores the committed value.
            name3.click()
            name3.type("Z")
            expect(name3).to_have_value("LinZ")
            name3.press("Escape")
            expect(name3).to_have_value("Lin")
            page.wait_for_timeout(150)

            # Reorder up moves Grace to position 1 and keeps the last change.
            stage.get_by_role("button", name="Move guest 2 up").click()
            expect(name1).to_have_value("Grace Hopper")
            expect(name2).to_have_value("Ada Lovelace")
            expect(stage).to_contain_text("Moved guest-2 to position 1")

            # Remove the second record and restore focus to the neighbor remove button.
            stage.get_by_role("button", name="Remove guest 2").click()
            expect(stage).to_contain_text("Count: 2")
            expect(name1).to_have_value("Grace Hopper")
            expect(name2).to_have_value("Lin")
            page.wait_for_function(
                "() => document.activeElement?.getAttribute('aria-label') === 'Remove guest 2'",
                timeout=4000,
            )

            # Add up to maxItems=4; once full Add is disabled and adds nothing.
            stage.get_by_role("button", name="Add guest").click()
            expect(stage).to_contain_text("Count: 3")
            stage.get_by_role("button", name="Add guest").click()
            expect(stage).to_contain_text("Count: 4")
            add_button = stage.get_by_role("button", name="Add guest")
            expect(add_button).to_be_disabled()
            page.evaluate(
                "() => document.querySelector('[role=button][aria-label=\"Add guest\"]')?.click()"
            )
            page.wait_for_timeout(150)
            expect(stage).to_contain_text("Count: 4")

            # Remove the two new records and then the originals to reach the empty state.
            stage.get_by_role("button", name="Remove guest 4").click()
            expect(stage).to_contain_text("Count: 3")
            stage.get_by_role("button", name="Remove guest 3").click()
            expect(stage).to_contain_text("Count: 2")
            stage.get_by_role("button", name="Remove guest 1").click()
            expect(stage).to_contain_text("Count: 1")
            stage.get_by_role("button", name="Remove guest 1").click()
            expect(stage).to_contain_text("Count: 0")
            expect(stage.get_by_text("No guest")).to_be_visible()
            stage.get_by_role("button", name="Add guest").click()
            expect(stage).to_contain_text("Count: 1")
            expect(stage.get_by_role("textbox", name="Name · guest 1", exact=True)).to_be_visible()

            set_mode(page, "dark")
            assert_clean_probe(page, "list-input", "dark")
            set_mode(page, "light")

            # -------------------------------------------------------------
            # SnapPaging: light/dark probes, buttons, view/item modes,
            # touch flick paging, reset and sidebar placement
            # -------------------------------------------------------------
            goto_ready(page, base_url, "snap-paging")
            current_group = page.evaluate(
                "() => document.querySelector('details.nav-group[data-contains-current=\"true\"]')?.dataset.groupId ?? null"
            )
            assert current_group == "utilities", f"SnapPaging should sit in Utilities group, got {current_group}"

            for mode in ("light", "dark"):
                set_mode(page, mode)
                assert_clean_probe(page, "snap-paging", mode)
            set_mode(page, "light")
            stage = page.locator("#stage")
            expect(stage).to_contain_text("Page 1 of 3")
            expect(stage).to_contain_text("Mode: view")

            card = stage.get_by_text("Design", exact=True)
            base_box = card.bounding_box()
            assert base_box, "SnapPaging card missing"

            stage.get_by_role("button", name="Next page").click()
            expect(stage).to_contain_text("Page 2 of 3")
            expect(stage).to_contain_text("Settled on page 2")
            page.wait_for_timeout(420)
            page2_box = card.bounding_box()
            assert page2_box and abs((page2_box["x"] - base_box["x"]) + 344) <= 4, (base_box, page2_box)

            stage.get_by_role("button", name="Next page").click()
            expect(stage).to_contain_text("Page 3 of 3")
            expect(stage).to_contain_text("Settled on page 3")
            page.wait_for_timeout(420)
            page3_box = card.bounding_box()
            assert page3_box and abs((page3_box["x"] - base_box["x"]) + 684) <= 4, (base_box, page3_box)

            stage.get_by_role("button", name="Previous page").click()
            expect(stage).to_contain_text("Page 2 of 3")
            page.wait_for_timeout(350)

            stage.get_by_role("button", name="Reset", exact=True).click()
            expect(stage).to_contain_text("Page 1 of 3")
            page.wait_for_timeout(420)
            reset_box = card.bounding_box()
            assert reset_box and abs(reset_box["x"] - base_box["x"]) <= 3, (base_box, reset_box)

            # Item paging: 5 stops (one per card); one flick/step moves one item.
            stage.get_by_role("button", name="Item paging").click()
            expect(stage).to_contain_text("Mode: item")
            expect(stage).to_contain_text("Page 1 of 5")
            stage.get_by_role("button", name="Next page").click()
            expect(stage).to_contain_text("Page 2 of 5")
            expect(stage).to_contain_text("Settled on page 2")
            page.wait_for_timeout(420)
            item_box = card.bounding_box()
            assert item_box and abs((item_box["x"] - base_box["x"]) + 172) <= 4, (base_box, item_box)

            # Back to view paging and reset.
            stage.get_by_role("button", name="View paging").click()
            expect(stage).to_contain_text("Mode: view")
            expect(stage).to_contain_text("Page 2 of 4")
            stage.get_by_role("button", name="Reset", exact=True).click()
            expect(stage).to_contain_text("Page 1 of 3")
            page.wait_for_timeout(420)

            # Flicking the row left moves one view.
            viewport_box = stage.get_by_test_id("snap-paging-viewport").bounding_box()
            assert viewport_box, "SnapPaging viewport missing"
            y = viewport_box["y"] + viewport_box["height"] / 2
            x = viewport_box["x"] + viewport_box["width"] / 2
            page.mouse.move(x + 40, y)
            page.mouse.down()
            for step in range(1, 11):
                time.sleep(0.012)
                page.mouse.move(x + 40 - 17 * step, y)
            page.mouse.up()
            expect(stage).to_contain_text("Page 2 of 3", timeout=6000)
            expect(stage).to_contain_text("Settled on page 2", timeout=6000)
            page.wait_for_timeout(420)
            flick_box = card.bounding_box()
            assert flick_box and abs((flick_box["x"] - base_box["x"]) + 344) <= 5, (base_box, flick_box)

            set_mode(page, "dark")
            assert_clean_probe(page, "snap-paging", "dark")
            set_mode(page, "light")

            # Chinese route exists for both new pages.
            for slug in ("list-input", "snap-paging"):
                goto_ready(page, base_url, slug, locale="zh")
                expect(page.locator("main > h1")).to_be_visible()

            assert not page_errors, f"page errors: {page_errors}"
            browser.close()
    finally:
        httpd.shutdown()
        httpd.server_close()

    print("Wave 7 ListInput and SnapPaging Chromium E2E passed.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
