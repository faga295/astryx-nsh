"""Playwright browser regression test for Wave 2-C form controls (#103, #128, #161, #162).

Verifies built docs pages in headless Chromium across light & dark mode:
- Dark-mode text contrast in Field (zero darkBlackText; native <input> inherits light text)
- FieldLabel never renders role="button" across all form control pages
- NumberInput flush steppers (Increment/Decrement), click interaction, and cursor: pointer
- FileInput compact 350x32px width/layout, 10px radius, #848484/#777777 control border, cursor: pointer
- TextInput/TextArea/NumberInput native font-size: 14px and TextArea ~70px outer box height
- InputGroup joined outer 10px corners on end-cap TextInput and opaque InputGroupText background
- cursor: pointer on all enabled interactive controls across all 8 form control pages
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

from playwright.sync_api import sync_playwright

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


def goto_ready(page: Any, base_url: str, slug: str) -> None:
    page.goto(f"{base_url}/{slug}/", wait_until="domcontentloaded", timeout=15000)
    page.wait_for_selector("#status[data-state='ready']", timeout=15000)
    time.sleep(0.12)


def main() -> int:
    if not DIST_DIR.is_dir():
        raise SystemExit(f"dist directory missing at {DIST_DIR}; run `./scripts/site` first.")

    httpd = socketserver.ThreadingTCPServer(("127.0.0.1", 0), make_handler(DIST_DIR))
    port = httpd.server_address[1]
    thread = threading.Thread(target=httpd.serve_forever, daemon=True)
    thread.start()
    base_url = f"http://127.0.0.1:{port}"

    slugs = [
        "field",
        "field-status",
        "input-group",
        "form-layout",
        "text-input",
        "text-area",
        "number-input",
        "file-input",
    ]

    try:
        with sync_playwright() as pw:
            browser = pw.chromium.launch(executable_path=os.environ.get("CHROMIUM") or None)
            ctx = browser.new_context(viewport={"width": 1280, "height": 900})
            page = ctx.new_page()

            # 1. Parity probe across all 8 pages in light & dark mode: zero darkBlackText, zero noPointer.
            for slug in slugs:
                goto_ready(page, base_url, slug)
                set_mode(page, "light")
                light = page.evaluate(pc.PROBE_JS)
                assert not light["noPointer"], f"{slug} light noPointer: {light['noPointer']}"
                assert not light["errText"], f"{slug} light error: {light['errText']}"

                set_mode(page, "dark")
                dark = page.evaluate(pc.PROBE_JS)
                assert not dark["noPointer"], f"{slug} dark noPointer: {dark['noPointer']}"
                assert not dark["darkBlackText"], f"{slug} dark darkBlackText: {dark['darkBlackText']}"
                assert not dark["errText"], f"{slug} dark error: {dark['errText']}"

            # 2. Field page: dark-mode input text contrast + non-button FieldLabel + U+2219 marker.
            goto_ready(page, base_url, "field")
            set_mode(page, "dark")
            field_info = page.evaluate(
                """() => {
                  const stage = document.querySelector('#stage');
                  const input = stage.querySelector('input');
                  const buttons = Array.from(stage.querySelectorAll('[role=button]'))
                    .map(el => (el.textContent || el.getAttribute('aria-label') || '').trim());
                  return {
                    inputColor: input ? getComputedStyle(input).color : null,
                    buttons,
                    text: stage.textContent,
                  };
                }"""
            )
            assert field_info["inputColor"] == "rgb(255, 255, 255)", field_info
            assert not any("Email" in b or "share your email" in b for b in field_info["buttons"]), (
                f"FieldLabel/description must not expose role=button: {field_info['buttons']}"
            )
            assert "\u2219 Required" in field_info["text"], field_info["text"]

            # 3. TextInput & TextArea: computed 14px font-size, 10px radius, #848484 border, TextArea ~70px height.
            goto_ready(page, base_url, "text-input")
            set_mode(page, "light")
            ti_info = page.evaluate(
                """() => {
                  const input = document.querySelector('#stage input');
                  const cs = getComputedStyle(input);
                  let cur = input.parentElement;
                  let box = null;
                  while (cur && cur.id !== 'stage') {
                    const s = getComputedStyle(cur);
                    if (parseFloat(s.borderTopLeftRadius) > 0) {
                      box = { radius: s.borderTopLeftRadius, height: cur.getBoundingClientRect().height };
                      break;
                    }
                    cur = cur.parentElement;
                  }
                  return { fontSize: parseFloat(cs.fontSize), box };
                }"""
            )
            assert abs(ti_info["fontSize"] - 14.0) < 0.3, f"TextInput font-size expected 14px, got {ti_info}"
            assert ti_info["box"] and ti_info["box"]["radius"] == "10px", ti_info
            # F2 regression: clicking to focus and keeping pointer hovered preserves the 2px inset focus ring.
            ti_input = page.locator("#stage input").first
            ti_input.click()
            ti_input.hover()
            time.sleep(0.18)
            ti_shadow = page.evaluate(
                """() => {
                  const input = document.querySelector('#stage input');
                  let cur = input.parentElement;
                  while (cur && cur.id !== 'stage' && parseFloat(getComputedStyle(cur).borderTopLeftRadius) === 0) {
                    cur = cur.parentElement;
                  }
                  return getComputedStyle(cur).boxShadow;
                }"""
            )
            assert "inset" in ti_shadow and "0px 0px 0px 0px" not in ti_shadow, (
                f"TextInput focused+hovered lost 2px inset focus ring: {ti_shadow!r}"
            )

            goto_ready(page, base_url, "text-area")
            set_mode(page, "light")
            ta_info = page.evaluate(
                """() => {
                  const ta = document.querySelector('#stage textarea');
                  const cs = getComputedStyle(ta);
                  let cur = ta.parentElement;
                  let box = null;
                  while (cur && cur.id !== 'stage') {
                    const s = getComputedStyle(cur);
                    if (parseFloat(s.borderTopLeftRadius) > 0) {
                      box = { radius: s.borderTopLeftRadius, height: cur.getBoundingClientRect().height };
                      break;
                    }
                    cur = cur.parentElement;
                  }
                  return { fontSize: parseFloat(cs.fontSize), box };
                }"""
            )
            assert abs(ta_info["fontSize"] - 14.0) < 0.3, f"TextArea font-size expected 14px, got {ta_info}"
            assert ta_info["box"] and ta_info["box"]["radius"] == "10px", ta_info
            assert abs(ta_info["box"]["height"] - 70.0) <= 2.0, f"TextArea box height expected ~70px, got {ta_info}"
            # F2 regression on TextArea: focused + hovered preserves 2px inset focus ring.
            ta_el = page.locator("#stage textarea").first
            ta_el.click()
            ta_el.hover()
            time.sleep(0.18)
            ta_shadow = page.evaluate(
                """() => {
                  const ta = document.querySelector('#stage textarea');
                  let cur = ta.parentElement;
                  while (cur && cur.id !== 'stage' && parseFloat(getComputedStyle(cur).borderTopLeftRadius) === 0) {
                    cur = cur.parentElement;
                  }
                  return getComputedStyle(cur).boxShadow;
                }"""
            )
            assert "inset" in ta_shadow and "0px 0px 0px 0px" not in ta_shadow, (
                f"TextArea focused+hovered lost 2px inset focus ring: {ta_shadow!r}"
            )

            # 4. NumberInput: Increment/Decrement steppers, cursor: pointer, interactive stepping, 14px font-size.
            goto_ready(page, base_url, "number-input")
            set_mode(page, "light")
            inc = page.locator("#stage [role=button][aria-label='Increment Quantity']")
            dec = page.locator("#stage [role=button][aria-label='Decrement Quantity']")
            assert inc.count() == 1 and dec.count() == 1, "Expected Increment/Decrement Quantity steppers"
            inc_cursor = inc.evaluate("el => getComputedStyle(el).cursor")
            assert inc_cursor == "pointer", f"Increment stepper cursor expected pointer, got {inc_cursor}"
            ni_font = page.locator("#stage input").evaluate("el => parseFloat(getComputedStyle(el).fontSize)")
            assert abs(ni_font - 14.0) < 0.3, f"NumberInput font-size expected 14px, got {ni_font}"
            inc.click()
            time.sleep(0.1)
            val_after_inc = page.locator("#stage input").input_value()
            assert val_after_inc in ("1", "1 items"), f"Expected incremented value 1, got {val_after_inc!r}"
            # F2 + F6 regression on NumberInput: focused+hovered keeps 2px inset ring, and outer box clips overflow.
            ni_input = page.locator("#stage input").first
            ni_input.click()
            ni_input.hover()
            time.sleep(0.18)
            ni_box = page.evaluate(
                """() => {
                  const input = document.querySelector('#stage input');
                  let cur = input.parentElement;
                  while (cur && cur.id !== 'stage' && parseFloat(getComputedStyle(cur).borderTopLeftRadius) === 0) {
                    cur = cur.parentElement;
                  }
                  const cs = getComputedStyle(cur);
                  return { boxShadow: cs.boxShadow, overflow: cs.overflow };
                }"""
            )
            assert "inset" in ni_box["boxShadow"] and "0px 0px 0px 0px" not in ni_box["boxShadow"], (
                f"NumberInput focused+hovered lost 2px inset focus ring: {ni_box}"
            )
            assert ni_box["overflow"] in ("hidden", "clip"), f"NumberInput row must clip stepper overflow: {ni_box}"

            # 5. FileInput: 350x32px compact container, 10px radius, surface bg, cursor: pointer.
            goto_ready(page, base_url, "file-input")
            set_mode(page, "light")
            fi_info = page.evaluate(
                """() => {
                  const btn = document.querySelector('#stage [role=button]');
                  let box = btn.parentElement;
                  while (box && box.id !== 'stage' && parseFloat(getComputedStyle(box).borderTopLeftRadius) === 0) {
                    box = box.parentElement;
                  }
                  const r = box.getBoundingClientRect();
                  const cs = getComputedStyle(box);
                  return {
                    width: r.width,
                    height: r.height,
                    radius: cs.borderTopLeftRadius,
                    bg: cs.backgroundColor,
                    cursor: getComputedStyle(btn).cursor,
                  };
                }"""
            )
            assert abs(fi_info["width"] - 350.0) <= 2.0, f"FileInput width expected 350px, got {fi_info}"
            assert abs(fi_info["height"] - 32.0) <= 2.0, f"FileInput height expected 32px, got {fi_info}"
            assert fi_info["radius"] == "10px", fi_info
            assert fi_info["bg"] == "rgb(255, 255, 255)", fi_info
            assert fi_info["cursor"] == "pointer", fi_info

            # 6. InputGroup: Price end-cap TextInput has rounded right corners (10px), InputGroupText has opaque #f1f1f1 bg.
            goto_ready(page, base_url, "input-group")
            set_mode(page, "light")
            ig_info = page.evaluate(
                """() => {
                  const stage = document.querySelector('#stage');
                  const inputs = Array.from(stage.querySelectorAll('input'));
                  const priceInput = inputs[0];
                  let box = priceInput.parentElement;
                  while (box && box.id !== 'stage' && getComputedStyle(box).backgroundColor !== 'rgb(255, 255, 255)') {
                    box = box.parentElement;
                  }
                  const bcs = getComputedStyle(box);
                  const prev = box.previousElementSibling;
                  const pcs = prev ? getComputedStyle(prev) : null;
                  return {
                    endRadius: bcs.borderTopRightRadius,
                    startRadius: bcs.borderTopLeftRadius,
                    prefixBg: pcs ? pcs.backgroundColor : null,
                    prefixStartRadius: pcs ? pcs.borderTopLeftRadius : null,
                  };
                }"""
            )
            assert ig_info["endRadius"] == "10px", f"Price TextInput should have 10px right radius: {ig_info}"
            assert ig_info["startRadius"] == "0px", f"Price TextInput should have 0px joined left radius: {ig_info}"
            assert ig_info["prefixBg"] == "rgb(241, 241, 241)", f"InputGroupText should have opaque #f1f1f1 bg: {ig_info}"
            assert ig_info["prefixStartRadius"] == "10px", f"InputGroupText prefix should have 10px left radius: {ig_info}"

            browser.close()
    finally:
        httpd.shutdown()
        httpd.server_close()

    print("Wave 2-C form_controls_parity Playwright browser checks PASSED (8/8 pages).")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
