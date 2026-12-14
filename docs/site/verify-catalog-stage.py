"""Behavioral regression suite for #140 (stage background) and #150/#151/#152 (35 catalog pages).

Verifies:
1. Static guard: no mixed static text + reactive call children (or multi-expression children
   like `{a()} / {b()}`) inside <Text>/<Heading> in docs/examples/*/App.tsx.
2. #140 light/dark --docs-stage-bg canvas colors (#f1f1f1 light, #111111 dark), genuinely
   notifying the WASM playground via `astryx-appearance-change` and verifying dark-mode
   surface tokens render inside `#stage`.
3. Backdrop contrast regression: zero unbordered 1:1 surface blending (skipping 100%-occluded
   unbordered parents and recognizing NSH Web `.nsh-border` child borders) across grid-span,
   table-selection-toolbar, resize-handle, visually-hidden, section, and layout-content in
   both light and dark modes, plus zero empty ghost surface after Unselect All.
4. Finding 1 interactive regression: all 5 navigation/breadcrumb demos render initial
   reactive state text and update visibly after pointer interaction.
5. All 35 new catalog routes load cleanly in EN & ZH with zero console/page/WASM/HTTP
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
    "layout-content",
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


def _is_single_jsx_expr_container(body: str) -> bool:
    """Return True iff `body` is a single balanced `{...}` expression container."""
    s = body.strip()
    if not (s.startswith("{") and s.endswith("}")):
        return False
    depth = 0
    in_str: str | None = None
    escaped = False
    for idx, ch in enumerate(s):
        if escaped:
            escaped = False
            continue
        if in_str is not None:
            if ch == "\\":
                escaped = True
            elif ch == in_str:
                in_str = None
            continue
        if ch in ("'", '"', "`"):
            in_str = ch
        elif ch == "{":
            depth += 1
        elif ch == "}":
            depth -= 1
            if depth == 0:
                return idx == len(s) - 1
            if depth < 0:
                return False
    return False


def _iter_tag_bodies(src: str, tag_names: tuple[str, ...]) -> list[tuple[str, str]]:
    """Scan `<Tag ...>body</Tag>` handling `=>` / `{...}` expressions inside opening tags."""
    results: list[tuple[str, str]] = []
    open_re = re.compile(r"<(" + "|".join(tag_names) + r")\b")
    pos = 0
    n = len(src)
    while pos < n:
        m = open_re.search(src, pos)
        if not m:
            break
        tag = m.group(1)
        i = m.end()
        brace_depth = 0
        in_str: str | None = None
        escaped = False
        self_closing = False
        while i < n:
            ch = src[i]
            if escaped:
                escaped = False
                i += 1
                continue
            if in_str is not None:
                if ch == "\\":
                    escaped = True
                elif ch == in_str:
                    in_str = None
                i += 1
                continue
            if ch in ("'", '"', "`"):
                in_str = ch
            elif ch == "{":
                brace_depth += 1
            elif ch == "}":
                brace_depth = max(0, brace_depth - 1)
            elif brace_depth == 0 and ch == ">":
                self_closing = src[i - 1] == "/"
                i += 1
                break
            i += 1
        if self_closing:
            pos = i
            continue
        close_token = f"</{tag}>"
        close_idx = src.find(close_token, i)
        if close_idx == -1:
            break
        results.append((tag, src[i:close_idx]))
        pos = close_idx + len(close_token)
    return results


def find_mixed_reactive_text_in_source(src: str, label: str = "<snippet>") -> list[str]:
    """Return violations where `<Text>`/`<Heading>` mixes static text or multiple `{...}` with calls."""
    call_pat = re.compile(r"\{[^{}]*\([^{}]*\)[^{}]*\}")
    failures: list[str] = []
    for tag, raw_body in _iter_tag_bodies(src, ("Text", "Heading")):
        body = raw_body.strip()
        if not call_pat.search(body):
            continue
        if not _is_single_jsx_expr_container(body):
            failures.append(f"Mixed static/multi-expr + reactive call inside <{tag}> in {label}: {body!r}")
    return failures


def check_no_mixed_reactive_text() -> list[str]:
    failures: list[str] = []
    for app_tsx in sorted((REPO_ROOT / "docs/examples").glob("*/App.tsx")):
        rel = str(app_tsx.relative_to(REPO_ROOT))
        failures.extend(find_mixed_reactive_text_in_source(app_tsx.read_text(encoding="utf-8"), rel))
    # Self-test guard against multi-expression regression `{a()} / {b()}`
    probe = find_mixed_reactive_text_in_source("<Text>{a()} / {b()}</Text>", "self-test")
    if len(probe) != 1:
        failures.append(f"Static guard self-test failed: expected 1 hit on '{{a()}} / {{b()}}', got {len(probe)}")
    return failures


def wait_stage_ready(page) -> None:
    page.wait_for_function(
        "() => document.querySelector('#status')?.dataset.state === 'ready'",
        timeout=25000,
    )


def set_color_mode(page, mode: str) -> None:
    """Switch docs appearance AND notify the WASM playground runtime."""
    if mode == "dark":
        page.evaluate(
            """() => {
                document.documentElement.setAttribute('data-mode', 'dark');
                window.dispatchEvent(new Event('astryx-appearance-change'));
            }"""
        )
    else:
        page.evaluate(
            """() => {
                document.documentElement.removeAttribute('data-mode');
                window.dispatchEvent(new Event('astryx-appearance-change'));
            }"""
        )
    page.wait_for_timeout(160)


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
            const borderEdges = (el) => {
                const countEdges = (node) => {
                    const cs = getComputedStyle(node);
                    const edges = { top: false, right: false, bottom: false, left: false };
                    if (parseFloat(cs.borderTopWidth) > 0 && isOpaque(cs.borderTopColor)) edges.top = true;
                    if (parseFloat(cs.borderRightWidth) > 0 && isOpaque(cs.borderRightColor)) edges.right = true;
                    if (parseFloat(cs.borderBottomWidth) > 0 && isOpaque(cs.borderBottomColor)) edges.bottom = true;
                    if (parseFloat(cs.borderLeftWidth) > 0 && isOpaque(cs.borderLeftColor)) edges.left = true;
                    return edges;
                };
                const own = countEdges(el);
                for (const child of el.children) {
                    if (child.classList && child.classList.contains('nsh-border')) {
                        const c = countEdges(child);
                        own.top = own.top || c.top;
                        own.right = own.right || c.right;
                        own.bottom = own.bottom || c.bottom;
                        own.left = own.left || c.left;
                    }
                }
                return own;
            };
            const hasAnyBorder = (el) => {
                const e = borderEdges(el);
                return e.top || e.right || e.bottom || e.left;
            };
            const isOccludedBy = (ancestor, childRect) => {
                const ar = ancestor.getBoundingClientRect();
                return (
                    Math.abs(ar.left - childRect.left) <= 1.5 &&
                    Math.abs(ar.right - childRect.right) <= 1.5 &&
                    Math.abs(ar.top - childRect.top) <= 1.5 &&
                    Math.abs(ar.bottom - childRect.bottom) <= 1.5
                );
            };
            const isFramedByAncestorBorder = (el, childRect) => {
                let cur = el.parentElement;
                while (cur && cur !== preview) {
                    const e = borderEdges(cur);
                    if (e.top && e.right && e.bottom && e.left) {
                        const ar = cur.getBoundingClientRect();
                        if (
                            childRect.left >= ar.left - 1.5 &&
                            childRect.right <= ar.right + 1.5 &&
                            childRect.top >= ar.top - 1.5 &&
                            childRect.bottom <= ar.bottom + 1.5
                        ) {
                            return true;
                        }
                    }
                    cur = cur.parentElement;
                }
                return false;
            };
            const nearestVisibleBackdrop = (el, childRect) => {
                let cur = el.parentElement;
                while (cur && cur !== preview) {
                    const bg = getComputedStyle(cur).backgroundColor;
                    if (isOpaque(bg)) {
                        // Skip an unbordered ancestor that is 100% geometrically occluded by `el`.
                        if (!hasAnyBorder(cur) && isOccludedBy(cur, childRect)) {
                            cur = cur.parentElement;
                            continue;
                        }
                        return bg;
                    }
                    cur = cur.parentElement;
                }
                return stageBg;
            };
            const hits = [];
            for (const el of document.querySelectorAll('#stage *')) {
                if (el.classList && el.classList.contains('nsh-border')) continue;
                const cs = getComputedStyle(el);
                const r = el.getBoundingClientRect();
                if (r.width < 80 || r.height < 36) continue;
                if (!isOpaque(cs.backgroundColor)) continue;
                if (cs.boxShadow !== 'none') continue;
                if (hasAnyBorder(el)) continue;
                if (isFramedByAncestorBorder(el, r)) continue;
                const backdrop = nearestVisibleBackdrop(el, r);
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

            # 2. #140 light/dark stage background & verify WASM actually responds to dark toggle
            page.goto(urljoin(base_url, "en/card/"), wait_until="load")
            wait_stage_ready(page)
            light_var = page.evaluate(
                "() => getComputedStyle(document.documentElement).getPropertyValue('--docs-stage-bg').trim()"
            )
            light_bg = page.evaluate(
                "() => getComputedStyle(document.querySelector('.preview')).backgroundColor"
            )
            print(f"[#140 light] --docs-stage-bg={light_var!r}, .preview={light_bg!r}")
            if light_var != "#f1f1f1" or light_bg != "rgb(241, 241, 241)":
                failures.append(f"#140 light mismatch: var={light_var!r}, bg={light_bg!r}")

            set_color_mode(page, "dark")
            dark_var = page.evaluate(
                "() => getComputedStyle(document.documentElement).getPropertyValue('--docs-stage-bg').trim()"
            )
            dark_bg = page.evaluate(
                "() => getComputedStyle(document.querySelector('.preview')).backgroundColor"
            )
            dark_stage_bgs = page.evaluate(
                """() => Array.from(document.querySelectorAll('#stage *'))
                    .filter(e => !e.classList.contains('nsh-border'))
                    .map(e => getComputedStyle(e).backgroundColor)
                    .filter(bg => bg && bg !== 'rgba(0, 0, 0, 0)' && bg !== 'transparent')"""
            )
            print(f"[#140 dark]  --docs-stage-bg={dark_var!r}, .preview={dark_bg!r}, stage_bgs={dark_stage_bgs}")
            if dark_var not in ("#111111", "#111") or dark_bg != "rgb(17, 17, 17)":
                failures.append(f"#140 dark mismatch: var={dark_var!r}, bg={dark_bg!r}")
            if "rgb(255, 255, 255)" in dark_stage_bgs or "rgb(27, 27, 27)" not in dark_stage_bgs:
                failures.append(f"#140 dark WASM card did not switch to dark token: {dark_stage_bgs}")
            set_color_mode(page, "light")

            group_labels = page.evaluate(
                "() => Array.from(document.querySelectorAll('#nav summary.nav-group-toggle > span')).map(el => el.textContent.trim())"
            )
            for grp in EXPECTED_GROUPS:
                if grp not in group_labels:
                    failures.append(f"Missing sidebar group: {grp}")
            print(f"[sidebar] {len(group_labels)} groups; {len(EXPECTED_GROUPS)}/{len(EXPECTED_GROUPS)} expected groups present.")

            # 3. Backdrop contrast regression in REAL light & dark modes (with astryx-appearance-change)
            for slug in CONTRAST_CHECK_SLUGS:
                page.goto(urljoin(base_url, f"en/{slug}/"), wait_until="load")
                wait_stage_ready(page)
                for mode in ("light", "dark"):
                    set_color_mode(page, mode)
                    hits = find_blended_surfaces(page)
                    if hits:
                        failures.append(f"[contrast:{mode}] en/{slug}/ blended surfaces: {hits}")
                        print(f"FAIL [contrast:{mode}] en/{slug}/ -> {hits}")
                    else:
                        print(f"PASS [contrast:{mode}] en/{slug}/ (0 blended surfaces)")
            set_color_mode(page, "light")

            # 3b. Stage 3 Finding 1 regression: section Wash visible inside bordered Section,
            #     and table-selection-toolbar leaves zero blank ghost bar after Unselect All.
            page.goto(urljoin(base_url, "en/section/"), wait_until="load")
            wait_stage_ready(page)
            section_geom = page.evaluate(
                """() => {
                    const surfaces = Array.from(document.querySelectorAll('#stage *'))
                        .filter(e => !e.classList.contains('nsh-border'))
                        .map(e => ({ bg: getComputedStyle(e).backgroundColor, r: e.getBoundingClientRect(), text: (e.innerText || '').replace(/\\s+/g, ' ').trim() }))
                        .filter(x => x.bg === 'rgb(255, 255, 255)' || x.bg === 'rgb(241, 241, 241)');
                    return surfaces.map(s => ({ bg: s.bg, h: Math.round(s.r.height), text: s.text.slice(0, 40) }));
                }"""
            )
            white_s = [s for s in section_geom if s["bg"] == "rgb(255, 255, 255)"]
            muted_s = [s for s in section_geom if s["bg"] == "rgb(241, 241, 241)"]
            if not white_s or not muted_s or white_s[0]["h"] <= muted_s[0]["h"] + 20:
                failures.append(f"section outer white surface occluded by Wash: {section_geom}")
                print(f"FAIL [section-geom] {section_geom}")
            else:
                print(f"PASS [section-geom] outer white h={white_s[0]['h']}px > Wash h={muted_s[0]['h']}px")

            page.goto(urljoin(base_url, "en/table-selection-toolbar/"), wait_until="load")
            wait_stage_ready(page)
            page.locator("#stage").get_by_role("button", name="Unselect All").click()
            page.wait_for_timeout(200)
            ghosts = page.evaluate(
                """() => Array.from(document.querySelectorAll('#stage *'))
                    .filter(e => !e.classList.contains('nsh-border'))
                    .map(e => ({ bg: getComputedStyle(e).backgroundColor, r: e.getBoundingClientRect(), text: (e.innerText || '').trim() }))
                    .filter(x => x.bg === 'rgb(255, 255, 255)' && x.r.height >= 16 && x.text === '')"""
            )
            stage_text_after = page.locator("#stage").inner_text()
            if ghosts or "No rows selected." not in stage_text_after or "Select 3 rows" not in stage_text_after:
                failures.append(f"table-selection-toolbar after Unselect All: ghosts={ghosts}, text={stage_text_after!r}")
                print(f"FAIL [table-selection-toolbar-clear] ghosts={ghosts}")
            else:
                print("PASS [table-selection-toolbar-clear] 0 empty ghost bars; 'No rows selected.' + 'Select 3 rows' rendered")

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
