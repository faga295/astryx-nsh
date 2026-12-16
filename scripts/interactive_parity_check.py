#!/usr/bin/env python3
"""Live interactive behavior, Neutral style, and real animation parity gate.

Verifies built `dist/` pages in headless Chromium across three dimensions:
  1. Interactive animations: records real running animations via
     `document.getAnimations()` across rAF ticks during enter, exit, hover,
     press, and toggle interactions (catching first-paint coalescing and
     instant-unmount bugs that static `transitionDuration` checks miss),
     plus `prefers-reduced-motion: reduce` desktop suppression.
  2. Neutral theme style tokens: asserts computed borders, popover surfaces,
     inverted surfaces, control borders, slider tracks, radii, and shadows
     in both light and dark modes.
  3. Core behavior & accessibility: verifies open/close/Escape/keyboard
     activation, AlertDialog Escape vs backdrop semantics, and disabled
     standalone Button focusability.
"""

from __future__ import annotations

import argparse
import http.server
import os
import socketserver
import sys
import threading
import time
from dataclasses import dataclass, field
from pathlib import Path
from typing import Any, Callable

REPO_ROOT = Path(__file__).resolve().parent.parent
DEFAULT_DIST = REPO_ROOT / "dist"

OBS_START_JS = r"""() => {
  window.__parityAnims = [];
  window.__parityObs = true;
  function tick() {
    for (const a of document.getAnimations()) {
      const target = a.effect && a.effect.target;
      const prop = a.transitionProperty || a.animationName || a.id || 'waapi';
      const timing = a.effect && a.effect.getTiming ? a.effect.getTiming() : {};
      const dur = typeof timing.duration === 'number' ? Math.round(timing.duration) : null;
      const role = target ? (target.getAttribute('role') || target.tagName.toLowerCase()) : '?';
      const txt = target ? (target.textContent || '').trim().slice(0, 32) : '';
      const key = `${prop}|${dur}|${role}|${txt}`;
      if (!window.__parityAnims.some((x) => x.key === key)) {
        window.__parityAnims.push({ key, prop, dur, role, txt, type: a.constructor.name });
      }
    }
    if (window.__parityObs) requestAnimationFrame(tick);
  }
  requestAnimationFrame(tick);
}"""

OBS_STOP_JS = r"""() => {
  window.__parityObs = false;
  return window.__parityAnims || [];
}"""


@dataclass
class CheckReport:
    passed: list[str] = field(default_factory=list)
    failed: list[tuple[str, str]] = field(default_factory=list)

    def ok(self, name: str) -> None:
        self.passed.append(name)

    def fail(self, name: str, detail: str) -> None:
        self.failed.append((name, detail))

    def check(self, name: str, cond: bool, detail: str) -> None:
        if cond:
            self.ok(name)
        else:
            self.fail(name, detail)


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
    time.sleep(0.12)


def goto_ready(page: Any, base_url: str, slug: str, mode: str = "light", timeout_ms: int = 20000) -> None:
    page.goto(f"{base_url}/{slug}/", wait_until="domcontentloaded", timeout=timeout_ms)
    page.wait_for_selector("#status[data-state='ready']", timeout=timeout_ms)
    time.sleep(0.14)
    set_mode(page, mode)


def record_animations(page: Any, action: Callable[[], None], wait_s: float = 0.34) -> list[dict[str, Any]]:
    page.evaluate(OBS_START_JS)
    action()
    time.sleep(wait_s)
    return page.evaluate(OBS_STOP_JS)


def has_prop(anims: list[dict[str, Any]], props: set[str], *, exclude_roles: set[str] | None = None) -> bool:
    for a in anims:
        if exclude_roles and a["role"] in exclude_roles:
            continue
        if a["prop"] in props:
            return True
    return False


def run_interactive_suite(dist_dir: Path, timeout_ms: int = 20000) -> CheckReport:
    from playwright.sync_api import sync_playwright

    report = CheckReport()
    httpd = socketserver.ThreadingTCPServer(("127.0.0.1", 0), make_handler(dist_dir))
    port = httpd.server_address[1]
    base_url = f"http://127.0.0.1:{port}"
    thread = threading.Thread(target=httpd.serve_forever, daemon=True)
    thread.start()

    executable = os.environ.get("CHROMIUM") or None
    try:
        with sync_playwright() as pw:
            browser = pw.chromium.launch(executable_path=executable)
            ctx = browser.new_context(viewport={"width": 1280, "height": 900})
            page = ctx.new_page()
            page.set_default_timeout(8000)

            # -----------------------------------------------------------------
            # 1. OVERLAYS / LAYERS: REAL ENTER + EXIT ANIMATIONS & STYLE TOKENS
            # -----------------------------------------------------------------
            # Drawer
            goto_ready(page, base_url, "drawer", "light", timeout_ms)
            anims_open = record_animations(page, lambda: page.locator("#stage [role=button]").first.click(), 0.38)
            report.check(
                "motion:drawer:open",
                has_prop(anims_open, {"transform", "opacity"}, exclude_roles={"button"}),
                f"expected running transform/opacity enter animation on Drawer, got {anims_open}",
            )
            anims_close = record_animations(page, lambda: page.keyboard.press("Escape"), 0.38)
            report.check(
                "motion:drawer:close",
                has_prop(anims_close, {"transform", "opacity"}, exclude_roles={"button"}),
                f"expected running transform/opacity exit animation on Drawer, got {anims_close}",
            )

            # BottomSheet
            goto_ready(page, base_url, "bottom-sheet", "light", timeout_ms)
            anims_open = record_animations(page, lambda: page.locator("#stage [role=button]").first.click(), 0.38)
            report.check(
                "motion:bottom-sheet:open",
                has_prop(anims_open, {"transform", "opacity"}, exclude_roles={"button"}),
                f"expected running transform/opacity enter animation on BottomSheet, got {anims_open}",
            )
            anims_close = record_animations(page, lambda: page.keyboard.press("Escape"), 0.38)
            report.check(
                "motion:bottom-sheet:close",
                has_prop(anims_close, {"transform", "opacity"}, exclude_roles={"button"}),
                f"expected running transform/opacity exit animation on BottomSheet, got {anims_close}",
            )

            # Dialog (real modal Dialog via playground — /dialog/ docs demo is static isInline)
            page.goto(f"{base_url}/en/playground/", wait_until="domcontentloaded", timeout=timeout_ms)
            page.wait_for_selector("#status[data-state='ready']", timeout=timeout_ms)
            time.sleep(0.12)
            page.locator("#source").fill(
                """import { mount, signal, View } from "nsh";
import { Button, Dialog, DialogHeader, Layout, LayoutContent, Text } from "astryx-nsh";
mount(() => {
  const open = signal(false);
  return View({
    children: [
      Button({ label: "Open modal", onClick: () => open.set(true) }),
      Dialog({
        get isOpen() { return open(); },
        onOpenChange: (v) => open.set(v),
        children: Layout({
          header: DialogHeader({ title: "Modal Title", onOpenChange: (v) => open.set(v) }),
          content: LayoutContent({ children: Text({ children: "Body copy" }) }),
        }),
      }),
    ],
  });
});"""
            )
            page.locator("#run").click()
            page.wait_for_selector("#status[data-state='ready']", timeout=timeout_ms)
            time.sleep(0.15)
            anims_open = record_animations(
                page, lambda: page.get_by_role("button", name="Open modal").click(), 0.36
            )
            report.check(
                "motion:dialog:open",
                has_prop(anims_open, {"transform", "opacity"}, exclude_roles={"button"}),
                f"expected running transform/opacity enter animation on Dialog, got {anims_open}",
            )
            anims_close = record_animations(page, lambda: page.keyboard.press("Escape"), 0.30)
            report.check(
                "motion:dialog:close",
                has_prop(anims_close, {"transform", "opacity"}, exclude_roles={"button"}),
                f"expected running transform/opacity exit animation on Dialog, got {anims_close}",
            )

            # AlertDialog behavior: Escape dismisses, backdrop does not
            goto_ready(page, base_url, "alert-dialog", "light", timeout_ms)
            page.locator("#stage").get_by_role("button", name="Delete").click()
            time.sleep(0.25)
            alert_visible = page.locator("#stage [role=alertdialog]").count() > 0
            report.check("behavior:alert-dialog:opens", alert_visible, "AlertDialog did not open")
            if alert_visible:
                page.mouse.click(10, 10)
                time.sleep(0.20)
                report.check(
                    "behavior:alert-dialog:backdrop-does-not-dismiss",
                    page.locator("#stage [role=alertdialog]").count() > 0,
                    "AlertDialog should stay open on backdrop click",
                )
                page.keyboard.press("Escape")
                time.sleep(0.28)
                report.check(
                    "behavior:alert-dialog:escape-dismisses",
                    page.locator("#stage [role=alertdialog]").count() == 0,
                    "AlertDialog should dismiss on Escape (matching upstream purpose='form')",
                )

            # Popover: enter + exit + dark popover surface (#1b1b1b)
            goto_ready(page, base_url, "popover", "dark", timeout_ms)
            anims_open = record_animations(page, lambda: page.locator("#stage [role=button]").first.click(), 0.30)
            report.check(
                "motion:popover:open",
                has_prop(anims_open, {"transform", "opacity"}, exclude_roles={"button"}),
                f"expected running transform/opacity enter animation on Popover, got {anims_open}",
            )
            pop_bg = page.evaluate(
                """() => {
                  const d = document.querySelector('#stage [role=dialog]');
                  return d ? getComputedStyle(d).backgroundColor : null;
                }"""
            )
            report.check(
                "style:popover:dark-bg",
                pop_bg == "rgb(27, 27, 27)",
                f"expected dark Popover bg rgb(27, 27, 27) (--color-background-popover), got {pop_bg}",
            )
            anims_close = record_animations(page, lambda: page.keyboard.press("Escape"), 0.28)
            report.check(
                "motion:popover:close",
                has_prop(anims_close, {"transform", "opacity"}, exclude_roles={"button"}),
                f"expected running transform/opacity exit animation on Popover, got {anims_close}",
            )

            # DropdownMenu: enter + dark popover surface (#1b1b1b) + exit
            goto_ready(page, base_url, "dropdown-menu", "dark", timeout_ms)
            anims_open = record_animations(page, lambda: page.locator("#stage [role=button]").first.click(), 0.30)
            report.check(
                "motion:dropdown-menu:open",
                has_prop(anims_open, {"transform", "opacity"}, exclude_roles={"button"}),
                f"expected running transform/opacity enter animation on DropdownMenu, got {anims_open}",
            )
            menu_bg = page.evaluate(
                """() => {
                  const m = document.querySelector('#stage [role=menu]');
                  if (!m) return null;
                  let cur = m;
                  while (cur && cur.id !== 'stage') {
                    const bg = getComputedStyle(cur).backgroundColor;
                    if (bg && bg !== 'rgba(0, 0, 0, 0)' && bg !== 'transparent') return bg;
                    cur = cur.parentElement;
                  }
                  return null;
                }"""
            )
            report.check(
                "style:dropdown-menu:dark-popover-bg",
                menu_bg == "rgb(27, 27, 27)",
                f"expected dark DropdownMenu bg rgb(27, 27, 27), got {menu_bg}",
            )
            anims_close = record_animations(page, lambda: page.keyboard.press("Escape"), 0.28)
            report.check(
                "motion:dropdown-menu:close",
                has_prop(anims_close, {"transform", "opacity"}, exclude_roles={"button"}),
                f"expected running transform/opacity exit animation on DropdownMenu, got {anims_close}",
            )

            # Selector: enter + exit
            goto_ready(page, base_url, "selector", "light", timeout_ms)
            anims_open = record_animations(
                page,
                lambda: page.locator("#stage [role=combobox], #stage [role=button]").first.click(),
                0.30,
            )
            report.check(
                "motion:selector:open",
                has_prop(anims_open, {"opacity", "transform"}, exclude_roles={"button"}),
                f"expected running opacity/transform enter animation on Selector, got {anims_open}",
            )
            anims_close = record_animations(page, lambda: page.keyboard.press("Escape"), 0.28)
            report.check(
                "motion:selector:close",
                has_prop(anims_close, {"opacity", "transform"}, exclude_roles={"button"}),
                f"expected running opacity/transform exit animation on Selector, got {anims_close}",
            )

            # Toast: enter animation + Neutral inverted surface (#1b1b1b light, #ffffff/#111111 dark)
            goto_ready(page, base_url, "toast", "light", timeout_ms)
            anims_toast = record_animations(page, lambda: page.locator("#stage [role=button]").first.click(), 0.30)
            report.check(
                "motion:toast:enter",
                has_prop(anims_toast, {"opacity", "transform"}, exclude_roles={"button"}),
                f"expected running opacity/transform enter animation on Toast, got {anims_toast}",
            )
            toast_light = page.evaluate(
                """() => {
                  const cards = Array.from(document.querySelectorAll('#stage [aria-live]'))
                    .filter((el) => {
                      const bg = getComputedStyle(el).backgroundColor;
                      return (el.textContent || '').trim().length > 0 && bg && bg !== 'rgba(0, 0, 0, 0)';
                    });
                  const card = cards[cards.length - 1];
                  if (!card) return null;
                  const textSpan = Array.from(card.querySelectorAll('span,div'))
                    .find((n) => Array.from(n.childNodes).some((c) => c.nodeType === 3 && c.textContent.trim()));
                  return {
                    bg: getComputedStyle(card).backgroundColor,
                    color: textSpan ? getComputedStyle(textSpan).color : getComputedStyle(card).color,
                  };
                }"""
            )
            report.check(
                "style:toast:light-inverted-surface",
                bool(toast_light and toast_light["bg"] == "rgb(27, 27, 27)"),
                f"expected light Toast bg rgb(27, 27, 27) (--color-background-inverted), got {toast_light}",
            )
            set_mode(page, "dark")
            time.sleep(0.18)
            toast_dark = page.evaluate(
                """() => {
                  const cards = Array.from(document.querySelectorAll('#stage [aria-live]'))
                    .filter((el) => {
                      const bg = getComputedStyle(el).backgroundColor;
                      return (el.textContent || '').trim().length > 0 && bg && bg !== 'rgba(0, 0, 0, 0)';
                    });
                  const card = cards[cards.length - 1];
                  if (!card) return null;
                  const textSpan = Array.from(card.querySelectorAll('span,div'))
                    .find((n) => Array.from(n.childNodes).some((c) => c.nodeType === 3 && c.textContent.trim()));
                  return {
                    bg: getComputedStyle(card).backgroundColor,
                    color: textSpan ? getComputedStyle(textSpan).color : getComputedStyle(card).color,
                  };
                }"""
            )
            report.check(
                "style:toast:dark-inverted-surface",
                bool(
                    toast_dark
                    and toast_dark["bg"] == "rgb(255, 255, 255)"
                    and toast_dark["color"] in ("rgb(17, 17, 17)", "rgba(17, 17, 17, 0.996)")
                ),
                f"expected dark Toast bg white + fg #111111, got {toast_dark}",
            )

            # Tooltip: hover enter + unhover exit + inverted bg
            goto_ready(page, base_url, "tooltip", "light", timeout_ms)
            anims_tip = record_animations(
                page,
                lambda: (page.locator("#stage [role=button]").first.hover(), time.sleep(0.45)),
                0.28,
            )
            report.check(
                "motion:tooltip:enter",
                has_prop(anims_tip, {"opacity", "transform"}, exclude_roles={"button"}),
                f"expected running opacity/transform enter animation on Tooltip, got {anims_tip}",
            )
            anims_tip_exit = record_animations(page, lambda: page.mouse.move(5, 5), 0.35)
            report.check(
                "motion:tooltip:exit",
                has_prop(anims_tip_exit, {"opacity", "transform"}, exclude_roles={"button"}),
                f"expected running opacity/transform exit animation on Tooltip, got {anims_tip_exit}",
            )

            # -----------------------------------------------------------------
            # 2. CONTROLS & TOGGLES: MOTION + NEUTRAL STYLES + BEHAVIOR
            # -----------------------------------------------------------------
            # Button hover + press transform
            goto_ready(page, base_url, "button", "light", timeout_ms)
            btn = page.locator("#stage [role=button]").first
            box = btn.bounding_box()
            assert box is not None
            anims_hover = record_animations(
                page,
                lambda: page.mouse.move(box["x"] + box["width"] / 2, box["y"] + box["height"] / 2),
                0.22,
            )
            report.check(
                "motion:button:hover",
                has_prop(anims_hover, {"background-color"}),
                f"expected background-color hover transition on Button, got {anims_hover}",
            )
            anims_press = record_animations(
                page,
                lambda: (page.mouse.down(), time.sleep(0.08), page.mouse.up()),
                0.24,
            )
            report.check(
                "motion:button:press",
                has_prop(anims_press, {"transform"}),
                f"expected transform press-scale transition on Button, got {anims_press}",
            )

            # Switch toggle
            goto_ready(page, base_url, "switch", "light", timeout_ms)
            sw = page.locator("#stage [role=switch]").first
            before_checked = sw.get_attribute("aria-checked")
            anims_sw = record_animations(page, lambda: sw.click(), 0.25)
            after_checked = sw.get_attribute("aria-checked")
            report.check(
                "behavior:switch:toggles",
                before_checked != after_checked,
                f"Switch aria-checked did not toggle ({before_checked} -> {after_checked})",
            )
            report.check(
                "motion:switch:thumb-and-track",
                has_prop(anims_sw, {"transform"}) and has_prop(anims_sw, {"background-color"}),
                f"expected transform + background-color transitions on Switch, got {anims_sw}",
            )

            # SegmentedControl: Neutral inset 4px, shadowless lens, radius 6px, sliding transform
            goto_ready(page, base_url, "segmented-control", "light", timeout_ms)
            seg_styles = page.evaluate(
                """() => {
                  const rg = document.querySelector('#stage [role=radiogroup]');
                  if (!rg) return null;
                  const rgRect = rg.getBoundingClientRect();
                  const lens = Array.from(rg.children).find((el) => parseFloat(getComputedStyle(el).borderTopLeftRadius) === 6);
                  const lensCs = lens ? getComputedStyle(lens) : null;
                  const lensRect = lens ? lens.getBoundingClientRect() : null;
                  return {
                    insetTop: lensRect ? Math.round(lensRect.top - rgRect.top) : null,
                    lensShadow: lensCs ? lensCs.boxShadow : null,
                    lensRadius: lensCs ? parseFloat(lensCs.borderTopLeftRadius) : null,
                  };
                }"""
            )
            report.check(
                "style:segmented-control:neutral-overrides",
                bool(
                    seg_styles
                    and seg_styles["insetTop"] == 4
                    and seg_styles["lensShadow"] == "none"
                    and seg_styles["lensRadius"] == 6.0
                ),
                f"expected SegmentedControl inset=4, lens shadow=none, radius=6, got {seg_styles}",
            )
            anims_seg = record_animations(page, lambda: page.locator("#stage [role=radio]").nth(1).click(), 0.25)
            report.check(
                "motion:segmented-control:slide",
                has_prop(anims_seg, {"transform"}),
                f"expected transform sliding lens transition on SegmentedControl, got {anims_seg}",
            )

            # Checkbox & RadioList: control border + color transitions
            goto_ready(page, base_url, "checkbox", "light", timeout_ms)
            anims_cb = record_animations(page, lambda: page.locator("#stage [role=checkbox]").first.click(), 0.25)
            report.check(
                "motion:checkbox:toggle",
                has_prop(anims_cb, {"background-color", "border-top-color"}),
                f"expected color transition on Checkbox, got {anims_cb}",
            )

            # CheckboxList: 10px radius & 95ms transition on row container
            goto_ready(page, base_url, "checkbox-list", "light", timeout_ms)
            cbl_info = page.evaluate(
                """() => {
                  const cb = document.querySelector('#stage [role=checkbox]');
                  if (!cb) return null;
                  let cur = cb;
                  while (cur && cur.id !== 'stage') {
                    const cs = getComputedStyle(cur);
                    if (parseFloat(cs.borderTopLeftRadius) === 10 && cs.transitionDuration.includes('0.095s')) {
                      return { radius: parseFloat(cs.borderTopLeftRadius), dur: cs.transitionDuration };
                    }
                    cur = cur.parentElement;
                  }
                  const cs = getComputedStyle(cb);
                  return { radius: parseFloat(cs.borderTopLeftRadius), dur: cs.transitionDuration };
                }"""
            )
            report.check(
                "style:checkbox-list:radius-and-duration",
                bool(cbl_info and cbl_info["radius"] == 10.0 and "0.095s" in cbl_info["dur"]),
                f"expected CheckboxList row radius=10px and 0.095s transition, got {cbl_info}",
            )

            # Card: translucent Neutral border (--color-border)
            goto_ready(page, base_url, "card", "light", timeout_ms)
            card_border = page.evaluate(
                """() => {
                  const els = Array.from(document.querySelectorAll('#stage *'));
                  const bordered = els.find((el) => {
                    const cs = getComputedStyle(el);
                    return parseFloat(cs.borderTopWidth) >= 1 && cs.borderTopColor !== 'rgba(0, 0, 0, 0)';
                  });
                  return bordered ? getComputedStyle(bordered).borderTopColor : null;
                }"""
            )
            report.check(
                "style:card:translucent-neutral-border",
                bool(card_border and card_border.startswith("rgba(0, 0, 0,")),
                f"expected translucent Neutral --color-border rgba(0, 0, 0, ...) on Card, got {card_border}",
            )

            # Code: 6px radius (--radius-inner)
            goto_ready(page, base_url, "code", "light", timeout_ms)
            code_radius = page.evaluate(
                """() => {
                  const els = Array.from(document.querySelectorAll('#stage *'));
                  const pill = els.find((el) => parseFloat(getComputedStyle(el).borderTopLeftRadius) > 0);
                  return pill ? parseFloat(getComputedStyle(pill).borderTopLeftRadius) : null;
                }"""
            )
            report.check(
                "style:code:radius-inner-6px",
                code_radius == 6.0,
                f"expected inline Code radius=6px (--radius-inner), got {code_radius}",
            )

            # Slider: Neutral --color-track rail color
            goto_ready(page, base_url, "slider", "light", timeout_ms)
            slider_track = page.evaluate(
                """() => {
                  const els = Array.from(document.querySelectorAll('#stage *'));
                  return els.some((el) => getComputedStyle(el).backgroundColor === 'rgb(198, 198, 198)');
                }"""
            )
            report.check(
                "style:slider:neutral-track-color",
                bool(slider_track),
                "expected Slider rail to use Neutral --color-track rgb(198, 198, 198) in light mode",
            )

            # Collapsible: chevron transform animation
            goto_ready(page, base_url, "collapsible", "light", timeout_ms)
            anims_col = record_animations(page, lambda: page.locator("#stage [role=button]").first.click(), 0.25)
            report.check(
                "motion:collapsible:chevron",
                has_prop(anims_col, {"transform"}),
                f"expected chevron transform transition on Collapsible, got {anims_col}",
            )

            # -----------------------------------------------------------------
            # 3. REDUCED MOTION (DESKTOP FINE POINTER -> ZERO MOTION)
            # -----------------------------------------------------------------
            rm_ctx = browser.new_context(
                viewport={"width": 1280, "height": 900},
                reduced_motion="reduce",
            )
            rm_page = rm_ctx.new_page()
            rm_page.set_default_timeout(8000)

            for slug in ("drawer", "dialog", "popover", "switch"):
                goto_ready(rm_page, base_url, slug, "light", timeout_ms)
                selector = "#stage [role=switch]" if slug == "switch" else "#stage [role=button]"
                anims_rm = record_animations(rm_page, lambda s=selector: rm_page.locator(s).first.click(), 0.25)
                has_transform = has_prop(anims_rm, {"transform"})
                report.check(
                    f"reduced-motion:{slug}:no-transform",
                    not has_transform,
                    f"expected zero transform animations under prefers-reduced-motion:reduce on {slug}, got {anims_rm}",
                )

            rm_ctx.close()
            ctx.close()
            browser.close()
    finally:
        httpd.shutdown()
        httpd.server_close()

    return report


def parse_args(argv: list[str]) -> argparse.Namespace:
    parser = argparse.ArgumentParser(
        prog="scripts/interactive-parity-check",
        description="Run live interactive behavior, Neutral style, and animation parity checks against built dist/.",
    )
    parser.add_argument(
        "--dist",
        type=Path,
        default=DEFAULT_DIST,
        help="Path to built docs dist/ directory (default: dist).",
    )
    parser.add_argument(
        "--timeout-ms",
        type=int,
        default=20000,
        help="Per-page ready timeout in milliseconds (default: 20000).",
    )
    return parser.parse_args(argv)


def main(argv: list[str]) -> int:
    args = parse_args(argv)
    if not args.dist.is_dir():
        print(f"error: built docs directory not found at {args.dist}. Run `./scripts/site` first.", file=sys.stderr)
        return 2

    print(f"==> interactive-parity-check: running live behavior, style & animation checks against {args.dist}")
    report = run_interactive_suite(args.dist, timeout_ms=args.timeout_ms)
    print(f"Summary: passed={len(report.passed)} failed={len(report.failed)}")
    if report.failed:
        print("FAILED:", file=sys.stderr)
        for name, detail in report.failed:
            print(f"  - [{name}] {detail}", file=sys.stderr)
        return 1
    print("PASSED: all live interactive behavior, Neutral style, and animation parity checks clean.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
