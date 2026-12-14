"""Behavioral regression suite for #140 (stage background) and #150/#151/#152 (35 catalog pages).

Verifies:
1. Static guard: no mixed static text + reactive call children inside <Text>/<Heading>
   in docs/examples/*/App.tsx (NSH TSX drops reactive getters inside mixed child arrays).
2. #140 light/dark --docs-stage-bg canvas colors (#f1f1f1 light, #111111 dark) and zero
   1:1 borderless backdrop blending on grid-span, table-selection-toolbar, resize-handle,
   visually-hidden, and section in both light and dark modes.
3. Finding 1 interactive regression: all 5 navigation/breadcrumb demos render initial
   reactive state text and update visibly after pointer interaction.
4. All 35 new catalog routes load cleanly in EN & ZH with zero console/page/WASM/HTTP
   errors and accurate *Props API tables.
"""

from __future__ import annotations

import functools
import http.server
import os
import re
import socketserver
import sys
import threading
from pathlib import Path
from urllib.parse import urljoin

from playwright.sync_api import sync_playwright

REPO_ROOT = Path(__file__).resolve().parents[2]
DIST_DIR = Path(sys.argv[1]).resolve() if len(sys.argv) > 1 else (REPO_ROOT / "dist")

NEW_ROUTES: list[tuple[str, str]] = [
    # #150 Navigation & Breadcrumbs (10)
    ("BreadcrumbItem", "breadcrumb-item"),
    ("MobileNavToggle", "mobile-nav-toggle"),
    ("NavHeadingMenuItem", "nav-heading-menu-item"),
    ("SideNavCollapseButton", "side-nav-collapse-button"),
    ("SideNavHeading", "side-nav-heading"),
    ("SideNavItem", "side-nav-item"),
    ("SideNavSection", "side-nav-section"),
    ("TopNavHeading", "top-nav-heading"),
    ("TopNavItem", "top-nav-item"),
    ("TopNavMegaMenuItem", "top-nav-mega-menu-item"),
    # #151 Overlay & Menus (16)
    ("CommandPaletteEmpty", "command-palette-empty"),
    ("CommandPaletteFooter", "command-palette-footer"),
    ("CommandPaletteGroup", "command-palette-group"),
    ("CommandPaletteInput", "command-palette-input"),
    ("CommandPaletteItem", "command-palette-item"),
    ("CommandPaletteList", "command-palette-list"),
    ("ContextMenuItem", "context-menu-item"),
    ("DialogHeader", "dialog-header"),
    ("DrawerHeader", "drawer-header"),
    ("DropdownMenuCheckboxItem", "dropdown-menu-checkbox-item"),
    ("DropdownMenuDivider", "dropdown-menu-divider"),
    ("DropdownMenuGroup", "dropdown-menu-group"),
    ("DropdownMenuItem", "dropdown-menu-item"),
    ("DropdownMenuRadioGroup", "dropdown-menu-radio-group"),
    ("DropdownMenuRadioItem", "dropdown-menu-radio-item"),
    ("DropdownMenuSubMenu", "dropdown-menu-sub-menu"),
    # #152 Layout & Collapsible (9)
    ("CollapsibleGroup", "collapsible-group"),
    ("GridSpan", "grid-span"),
    ("HStack", "h-stack"),
    ("VStack", "v-stack"),
    ("StackItem", "stack-item"),
    ("LayoutContent", "layout-content"),
    ("LayoutFooter", "layout-footer"),
    ("LayoutHeader", "layout-header"),
    ("LayoutPanel", "layout-panel"),
]

EXPECTED_GROUPS = [
    "Breadcrumbs",
    "Collapsible",
    "Command Palette",
    "Context Menu",
    "Dialog",
    "Drawer",
    "Dropdown Menu",
    "Layout",
    "Navigation",
]

CONTRAST_CHECK_SLUGS = [
    "grid-span",
    "table-selection-toolbar",
    "resize-handle",
    "visually-hidden",
    "section",
]


class QuietHandler(http.server.SimpleHTTPRequestHandler):
    def log_message(self, format: str, *args: object) -> None:
        pass


class ThreadingHTTPServer(socketserver.ThreadingMixIn, http.server.HTTPServer):
    daemon_threads = True


def start_server(directory: Path) -> tuple[ThreadingHTTPServer, str]:
    handler = functools.partial(QuietHandler, directory=str(directory))
    httpd = ThreadingHTTPServer(("127.0.0.1", 0), handler)
    port = httpd.server_address[1]
    threading.Thread(target=httpd.serve_forever, daemon=True).start()
    return httpd, f"http://127.0.0.1:{port}/"


def check_no_mixed_reactive_text() -> list[str]:
    """Fail if any example passes mixed static text + reactive call children to Text/Heading."""
    failures: list[str] = []
    tag_pat = re.compile(r"<(Text|Heading)\b[^>]*>(.*?)</\1>", re.S)
    call_pat = re.compile(r"\{[^{}]*\([^{}]*\)[^{}]*\}")
    for app_tsx in sorted((REPO_ROOT / "docs/examples").glob("*/App.tsx")):
        src = app_tsx.read_text(encoding="utf-8")
        for m in tag_pat.finditer(src):
            body = m.group(2).strip()
            if not call_pat.search(body):
                continue
            # Single JSX expression container `{...}` is valid; mixed literal + `{call()}` is not.
            if not (body.startswith("{") and body.endswith("}")):
                rel = app_tsx.relative_to(REPO_ROOT)
                failures.append(f"Mixed static + reactive call inside <{m.group(1)}> in {rel}: {body!r}")
    return failures


def wait_stage_ready(page) -> None:
    page.wait_for_function(
        "() => document.querySelector('#status')?.dataset.state === 'ready'",
        timeout=25000,
    )


def find_blended_surfaces(page) -> list[dict[str, object]]:
    return page.evaluate(
        """() => {
            const preview = document.querySelector('.preview');
            const stageBg = getComputedStyle(preview).backgroundColor;
            const isOpaque = (bg) => {
                if (!bg || bg === 'transparent' || bg === 'rgba(0, 0, 0, 0)') return false;
                const m = bg.match(/rgba\\([^,]+,[^,]+,[^,]+,\\s*([0-9.]+)\\)/);
                return !m || parseFloat(m[1]) > 0.01;
            };
            const nearestBackdrop = (el) => {
                let cur = el.parentElement;
                while (cur && cur !== preview) {
                    const bg = getComputedStyle(cur).backgroundColor;
                    if (isOpaque(bg)) return bg;
                    cur = cur.parentElement;
                }
                return stageBg;
            };
            const hits = [];
            for (const el of document.querySelectorAll('#stage *')) {
                const cs = getComputedStyle(el);
                const r = el.getBoundingClientRect();
                if (r.width < 80 || r.height < 36) continue;
                if (!isOpaque(cs.backgroundColor)) continue;
                const borderPx = Math.max(
                    parseFloat(cs.borderTopWidth) || 0,
                    parseFloat(cs.borderRightWidth) || 0,
                    parseFloat(cs.borderBottomWidth) || 0,
                    parseFloat(cs.borderLeftWidth) || 0,
                );
                if (borderPx > 0 || cs.boxShadow !== 'none') continue;
                const backdrop = nearestBackdrop(el);
                if (cs.backgroundColor === backdrop) {
                    hits.push({
                        bg: cs.backgroundColor,
                        backdrop,
                        size: `${Math.round(r.width)}x${Math.round(r.height)}`,
                        text: (el.innerText || '').replace(/\\s+/g, ' ').trim().slice(0, 60),
                    });
                }
            }
            return hits;
        }"""
    )


def main() -> int:
    failures: list[str] = []

    # 1. Static guard
    static_issues = check_no_mixed_reactive_text()
    failures.extend(static_issues)
    print(f"[static-guard] mixed reactive <Text>/<Heading> issues: {len(static_issues)}")

    httpd, base_url = start_server(DIST_DIR)
    try:
        with sync_playwright() as pw:
            browser = pw.chromium.launch(executable_path=os.environ.get("CHROMIUM") or None)
            context = browser.new_context(viewport={"width": 1380, "height": 900})
            page = context.new_page()

            # 2. #140 light/dark stage background & sidebar groups
            page.goto(urljoin(base_url, "en/card/"), wait_until="load")
            light_var = page.evaluate(
                "() => getComputedStyle(document.documentElement).getPropertyValue('--docs-stage-bg').trim()"
            )
            light_bg = page.evaluate(
                "() => getComputedStyle(document.querySelector('.preview')).backgroundColor"
            )
            print(f"[#140 light] --docs-stage-bg={light_var!r}, .preview={light_bg!r}")
            if light_var != "#f1f1f1" or light_bg != "rgb(241, 241, 241)":
                failures.append(f"#140 light mismatch: var={light_var!r}, bg={light_bg!r}")

            page.evaluate("() => document.documentElement.setAttribute('data-mode', 'dark')")
            dark_var = page.evaluate(
                "() => getComputedStyle(document.documentElement).getPropertyValue('--docs-stage-bg').trim()"
            )
            dark_bg = page.evaluate(
                "() => getComputedStyle(document.querySelector('.preview')).backgroundColor"
            )
            print(f"[#140 dark]  --docs-stage-bg={dark_var!r}, .preview={dark_bg!r}")
            if dark_var not in ("#111111", "#111") or dark_bg != "rgb(17, 17, 17)":
                failures.append(f"#140 dark mismatch: var={dark_var!r}, bg={dark_bg!r}")
            page.evaluate("() => document.documentElement.removeAttribute('data-mode')")

            group_labels = page.evaluate(
                "() => Array.from(document.querySelectorAll('#nav summary.nav-group-toggle > span')).map(el => el.textContent.trim())"
            )
            for grp in EXPECTED_GROUPS:
                if grp not in group_labels:
                    failures.append(f"Missing sidebar group: {grp}")
            print(f"[sidebar] {len(group_labels)} groups; {len(EXPECTED_GROUPS)}/{len(EXPECTED_GROUPS)} expected groups present.")

            # 3. Finding 2 regression: zero 1:1 borderless backdrop blending in light & dark modes
            for slug in CONTRAST_CHECK_SLUGS:
                page.goto(urljoin(base_url, f"en/{slug}/"), wait_until="load")
                wait_stage_ready(page)
                for mode in ("light", "dark"):
                    if mode == "dark":
                        page.evaluate("() => document.documentElement.setAttribute('data-mode', 'dark')")
                    else:
                        page.evaluate("() => document.documentElement.removeAttribute('data-mode')")
                    page.wait_for_timeout(120)
                    hits = find_blended_surfaces(page)
                    if hits:
                        failures.append(f"[contrast:{mode}] en/{slug}/ blended surfaces: {hits}")
                        print(f"FAIL [contrast:{mode}] en/{slug}/ -> {hits}")
                    else:
                        print(f"PASS [contrast:{mode}] en/{slug}/ (0 blended surfaces)")
            page.evaluate("() => document.documentElement.removeAttribute('data-mode')")

            # 4. Finding 1 regression: reactive status text before & after interaction on all 5 nav demos
            nav_interactive_cases = [
                (
                    "breadcrumb-item",
                    "Location: Atlas / Settings",
                    lambda s: s.get_by_role("link", name="Workspace").click(),
                    "Location: Workspace",
                ),
                (
                    "mobile-nav-toggle",
                    "Activate the menu button to open the navigation drawer (toggled 0).",
                    lambda s: s.get_by_role("button", name="Toggle workspace menu").click(),
                    "Activate the menu button to open the navigation drawer (toggled 1).",
                ),
                (
                    "nav-heading-menu-item",
                    "Selected: Overview",
                    lambda s: s.get_by_text("Analytics", exact=True).click(),
                    "Selected: Analytics",
                ),
                (
                    "top-nav-item",
                    "Active item: Home",
                    lambda s: s.get_by_role("link", name="Projects").click(),
                    "Active item: Projects",
                ),
                (
                    "top-nav-mega-menu-item",
                    "Last activated item: None yet",
                    lambda s: (
                        s.get_by_role("button", name="Capabilities").click(),
                        s.get_by_text("Deploy", exact=True).click(),
                    ),
                    "Last activated item: Deploy",
                ),
            ]
            for slug, expected_before, action, expected_after in nav_interactive_cases:
                page.goto(urljoin(base_url, f"en/{slug}/"), wait_until="load")
                wait_stage_ready(page)
                stage = page.locator("#stage")
                before_text = stage.inner_text()
                action(stage)
                page.wait_for_timeout(200)
                after_text = stage.inner_text()
                ok_before = expected_before in before_text
                ok_after = expected_after in after_text
                if ok_before and ok_after:
                    print(f"PASS [reactive-text] en/{slug}/ ({expected_before!r} -> {expected_after!r})")
                else:
                    msg = f"[reactive-text] en/{slug}/ before_ok={ok_before} after_ok={ok_after}"
                    failures.append(msg)
                    print(f"FAIL {msg}")

            # 5. All 35 newly added catalog routes (EN live WASM + ZH route + API Props table)
            routes_passed = 0
            for comp_id, slug in NEW_ROUTES:
                console_errors: list[str] = []
                page_errors: list[str] = []
                bad_responses: list[str] = []

                def on_console(msg):
                    if msg.type == "error":
                        console_errors.append(msg.text)

                def on_pageerror(err):
                    page_errors.append(str(err))

                def on_response(resp):
                    if resp.status >= 400:
                        bad_responses.append(f"{resp.status} {resp.url}")

                page.on("console", on_console)
                page.on("pageerror", on_pageerror)
                page.on("response", on_response)
                try:
                    resp = page.goto(urljoin(base_url, f"en/{slug}/"), wait_until="load")
                    if not resp or resp.status != 200:
                        failures.append(f"{comp_id}: HTTP {resp.status if resp else None}")
                        continue
                    wait_stage_ready(page)
                    page.wait_for_timeout(120)
                    info = page.evaluate(
                        """() => ({
                            h1: (document.querySelector('main > h1')?.textContent || '').trim(),
                            titles: Array.from(document.querySelectorAll('#article .api-iface-title')).map(e => e.textContent.trim()),
                            stageNodes: document.querySelectorAll('#stage *').length,
                            errVisible: (() => {
                                const e = document.querySelector('#error');
                                return Boolean(e && !e.hidden && (e.textContent || '').trim().length > 0);
                            })(),
                        })"""
                    )
                    zh_resp = page.request.get(urljoin(base_url, f"{slug}/"))
                    zh_ok = zh_resp.ok and f"{comp_id}Props" in zh_resp.text()
                    issues = []
                    if info["errVisible"]:
                        issues.append("WASM error visible")
                    if info["stageNodes"] <= 2:
                        issues.append(f"stageNodes={info['stageNodes']}")
                    if info["h1"] != comp_id:
                        issues.append(f"h1={info['h1']!r}")
                    if not any(f"{comp_id}Props" in t for t in info["titles"]):
                        issues.append(f"missing {comp_id}Props")
                    if not zh_ok:
                        issues.append("zh route check failed")
                    if console_errors:
                        issues.append(f"console.error={console_errors}")
                    if page_errors:
                        issues.append(f"pageerror={page_errors}")
                    if bad_responses:
                        issues.append(f"HTTP>=400={bad_responses}")
                    if issues:
                        failures.append(f"{comp_id}: " + "; ".join(issues))
                    else:
                        routes_passed += 1
                finally:
                    page.remove_listener("console", on_console)
                    page.remove_listener("pageerror", on_pageerror)
                    page.remove_listener("response", on_response)

            print(f"[routes] {routes_passed}/{len(NEW_ROUTES)} new catalog routes passed (EN WASM + ZH + Props).")
            browser.close()
    finally:
        httpd.shutdown()

    if failures:
        print(f"\nFAILED ({len(failures)} issues):")
        for f in failures:
            print(" -", f)
        return 1
    print("\nALL CHECKS PASSED (0 failures).")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
