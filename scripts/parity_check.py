#!/usr/bin/env python3
"""Headless Chromium parity guard for built Astryx NSH docs pages.

Checks built `dist/` component pages for:
  (a) zero page / WASM / stage render errors
  (b) zero dark-mode black-on-dark text regressions
  (c) zero non-pointer cursor regressions on enabled interactive controls
  (d) zero focusable [role="option"] regressions
  (e) upstream non-hook component catalog parity tracking
"""

from __future__ import annotations

import argparse
import glob
import http.server
import json
import os
import re
import socketserver
import sys
import threading
import time
from pathlib import Path
from typing import Any

REPO_ROOT = Path(__file__).resolve().parent.parent
DEFAULT_DIST = REPO_ROOT / "dist"
DEFAULT_BASELINE = REPO_ROOT / "scripts" / "parity-baseline.json"
CATALOG_GLOB = str(REPO_ROOT / "docs" / "site" / "src" / "catalog" / "*.json")
SRC_INDEX = REPO_ROOT / "src" / "index.ts"

# Upstream directories that are internal helpers, contexts, or split across
# dedicated component modules in astryx-nsh (for example `Chat` -> `Chat*`).
UPSTREAM_IGNORED_DIRS = {
    "Chat",
    "InteractiveRoleContext",
    "NavItem",
    "SizeContext",
}

PROBE_JS = r"""() => {
  const stage = document.querySelector('#stage');
  if (!stage) return { missingStage: true };
  const rect = stage.getBoundingClientRect();
  const interactiveSelector = [
    '[role=button]',
    '[role=tab]',
    '[role=checkbox]',
    '[role=switch]',
    '[role=radio]',
    '[role=option]',
    '[role=menuitem]',
    '[role=link]',
    '[role=slider]',
    'a',
    'button',
  ].join(',');
  const interactive = Array.from(stage.querySelectorAll(interactiveSelector));
  const interactiveCursors = new Set([
    'pointer',
    'grab',
    'grabbing',
    'col-resize',
    'row-resize',
    'ew-resize',
    'ns-resize',
  ]);
  const noPointer = [];
  for (const el of interactive) {
    const cs = getComputedStyle(el);
    const desc = (el.getAttribute('aria-description') || '').trim();
    // Matches the exact standalone state token emitted by
    // `interaction::disabled_accessibility_description` for NSH 0.11.1
    // `DisabledTabStop::Focusable` controls (where `nsh-platform-web` cannot
    // emit `aria-disabled="true"` alongside `tabIndex="0"`).
    const focusableDisabled =
      el.tagName !== 'BUTTON' &&
      cs.cursor === 'default' &&
      desc
        .split(/\.\s+/)
        .some((seg) => /^(?:disabled(?:[.:;]|$)|已禁用(?:[.:：。]|$))/i.test(seg.trim()));
    const disabled =
      el.getAttribute('aria-disabled') === 'true' ||
      Boolean(el.disabled) ||
      focusableDisabled;
    const r = el.getBoundingClientRect();
    if (!disabled && !interactiveCursors.has(cs.cursor) && r.width > 0 && r.height > 0) {
      noPointer.push({
        role: el.getAttribute('role') || el.tagName.toLowerCase(),
        text: (el.textContent || el.getAttribute('aria-label') || '').trim().slice(0, 48),
        cursor: cs.cursor,
      });
    }
  }
  const focusableOptions = Array.from(stage.querySelectorAll('[role=option]'))
    .filter((el) => el.tabIndex >= 0)
    .map((el) => (el.textContent || el.getAttribute('aria-label') || '<option>').trim().slice(0, 48));
  const darkMode = document.documentElement.dataset.mode === 'dark';
  const darkBlackText = [];
  if (darkMode) {
    for (const el of stage.querySelectorAll('span,div,input,textarea,p,a,button')) {
      const cs = getComputedStyle(el);
      const r = el.getBoundingClientRect();
      if (r.width === 0 || r.height === 0) continue;
      let clippedHidden = false;
      let anc = el;
      while (anc && anc !== stage) {
        const acs = getComputedStyle(anc);
        const clipsX = acs.overflowX === 'hidden' || acs.overflowX === 'clip';
        const clipsY = acs.overflowY === 'hidden' || acs.overflowY === 'clip';
        if (clipsX || clipsY) {
          const ar = anc.getBoundingClientRect();
          const hiddenX =
            clipsX && (ar.width <= 1 || r.right <= ar.left || r.left >= ar.right);
          const hiddenY =
            clipsY && (ar.height <= 1 || r.bottom <= ar.top || r.top >= ar.bottom);
          if (hiddenX || hiddenY) {
            clippedHidden = true;
            break;
          }
        }
        anc = anc.parentElement;
      }
      if (clippedHidden) continue;
      const directText = Array.from(el.childNodes).some(
        (n) => n.nodeType === 3 && n.textContent.trim().length > 0,
      );
      const isInput = el.tagName === 'INPUT' || el.tagName === 'TEXTAREA';
      if ((directText || isInput) && (cs.color === 'rgb(0, 0, 0)' || cs.color === 'rgb(17, 17, 17)')) {
        let bgLight = false;
        let cur = el;
        while (cur && cur !== stage) {
          const bg = getComputedStyle(cur).backgroundColor;
          const m = bg.match(/rgba?\((\d+),\s*(\d+),\s*(\d+)(?:,\s*([\d.]+))?\)/);
          if (m && (m[4] === undefined || parseFloat(m[4]) > 0.5)) {
            const lum = 0.2126 * (+m[1]) + 0.7152 * (+m[2]) + 0.0722 * (+m[3]);
            if (lum > 140) bgLight = true;
            break;
          }
          cur = cur.parentElement;
        }
        if (!bgLight) {
          darkBlackText.push({
            tag: el.tagName.toLowerCase(),
            text: (isInput ? (el.value || el.placeholder || '<input>') : el.textContent.trim()).slice(0, 48),
            color: cs.color,
          });
        }
      }
    }
  }
  const errEl = document.querySelector('#error');
  const errText = errEl && !errEl.hidden ? errEl.textContent.trim() : '';
  const statusEl = document.querySelector('#status');
  const statusState = statusEl ? statusEl.dataset.state || '' : '';
  return {
    childCount: stage.children.length,
    stageH: rect.height,
    interactiveCount: interactive.length,
    noPointer: noPointer.slice(0, 10),
    focusableOptions: focusableOptions.slice(0, 10),
    darkBlackText: darkBlackText.slice(0, 10),
    errText,
    statusState,
  };
}"""


def load_catalog() -> list[dict[str, str]]:
    items: list[dict[str, str]] = []
    for path in sorted(glob.glob(CATALOG_GLOB)):
        data = json.loads(Path(path).read_text(encoding="utf-8"))
        items.append(
            {
                "id": data["id"],
                "slug": data["slug"].strip("/"),
                "raw_slug": data["slug"],
            }
        )
    return items


def load_baseline(path: Path) -> dict[str, list[str]]:
    if not path.exists():
        return {
            "darkBlackText": [],
            "noPointer": [],
            "focusableOptions": [],
            "upstreamNonHookCatalogGaps": [],
        }
    data = json.loads(path.read_text(encoding="utf-8"))
    return {
        "darkBlackText": sorted(set(data.get("darkBlackText", []))),
        "noPointer": sorted(set(data.get("noPointer", []))),
        "focusableOptions": sorted(set(data.get("focusableOptions", []))),
        "upstreamNonHookCatalogGaps": sorted(
            set(data.get("upstreamNonHookCatalogGaps", []))
        ),
    }


def save_baseline(path: Path, baseline: dict[str, list[str]]) -> None:
    payload = {
        "schemaVersion": 1,
        "notes": (
            "Tracked pre-existing parity violations from Foundation #156. "
            "Downstream component PRs should shrink these lists toward zero and verify "
            "with `scripts/parity-check --strict --components <slug,...>`."
        ),
        "darkBlackText": sorted(set(baseline["darkBlackText"])),
        "noPointer": sorted(set(baseline["noPointer"])),
        "focusableOptions": sorted(set(baseline["focusableOptions"])),
        "upstreamNonHookCatalogGaps": sorted(
            set(baseline["upstreamNonHookCatalogGaps"])
        ),
    }
    path.write_text(json.dumps(payload, indent=2) + "\n", encoding="utf-8")


def filter_catalog(
    catalog: list[dict[str, str]], requested: str | None
) -> list[dict[str, str]]:
    if not requested:
        return catalog
    tokens = [t.strip().strip("/") for t in requested.split(",") if t.strip()]
    wanted_lower = {t.lower() for t in tokens}
    selected = [
        item
        for item in catalog
        if item["slug"].lower() in wanted_lower or item["id"].lower() in wanted_lower
    ]
    found_keys = {i["slug"].lower() for i in selected} | {
        i["id"].lower() for i in selected
    }
    unknown = [t for t in tokens if t.lower() not in found_keys]
    if unknown:
        raise SystemExit(f"error: unknown component slug/id(s): {', '.join(unknown)}")
    return selected


def local_exported_identifiers() -> set[str]:
    if not SRC_INDEX.exists():
        return set()
    source = SRC_INDEX.read_text(encoding="utf-8")
    return set(re.findall(r"\b([A-Z][A-Za-z0-9_]*)\b", source))


def display_path(path: Path) -> str:
    try:
        return str(path.resolve().relative_to(REPO_ROOT))
    except ValueError:
        return str(path)


def discover_upstream_components(upstream_dir: Path) -> tuple[set[str], list[str]]:
    """Collect PascalCase non-hook component names from upstream core & richtext packages."""
    components: set[str] = set()
    errors: list[str] = []
    for pkg in ("core", "richtext"):
        pkg_src = upstream_dir / "packages" / pkg / "src"
        if not pkg_src.is_dir():
            errors.append(f"upstream package directory not found: {pkg_src}")
            continue
        for entry in pkg_src.iterdir():
            name = entry.name
            if not name[:1].isupper():
                continue
            if entry.is_dir():
                if name not in UPSTREAM_IGNORED_DIRS:
                    components.add(name)
            elif (
                entry.is_file()
                and entry.suffix == ".tsx"
                and ".test." not in name
                and ".spec." not in name
                and ".stories." not in name
            ):
                stem = entry.stem
                if stem not in UPSTREAM_IGNORED_DIRS:
                    components.add(stem)
    return components, errors


def check_catalog_parity(
    catalog: list[dict[str, str]],
    selected: list[dict[str, str]],
    dist_dir: Path,
    baseline: dict[str, list[str]],
    upstream_dir: Path | None,
    strict: bool,
    scoped: bool,
) -> tuple[list[str], list[str], list[str], list[str]]:
    """Returns (fatal_errors, policy_errors, stale_gaps, detected_upstream_gaps)."""
    fatal_errors: list[str] = []
    policy_errors: list[str] = []
    stale_gaps: list[str] = []

    for item in selected:
        page_html = dist_dir / item["slug"] / "index.html"
        if not page_html.is_file():
            fatal_errors.append(f"missing built docs page: {display_path(page_html)}")

    exported = local_exported_identifiers()
    catalog_ids = {item["id"] for item in catalog}
    present_locally = exported | catalog_ids

    tracked_gaps = baseline["upstreamNonHookCatalogGaps"]
    for name in tracked_gaps:
        if name in present_locally:
            stale_gaps.append(name)

    detected_gaps = list(tracked_gaps)
    if upstream_dir is not None:
        upstream_components, scan_errors = discover_upstream_components(upstream_dir)
        fatal_errors.extend(scan_errors)
        if not scan_errors:
            detected_gaps = sorted(upstream_components - present_locally)
            if not strict:
                untracked = sorted(set(detected_gaps) - set(tracked_gaps))
                if untracked:
                    policy_errors.append(
                        "untracked upstream non-hook component gap(s): "
                        + ", ".join(untracked)
                    )

    if strict and not scoped and not fatal_errors and detected_gaps:
        policy_errors.append(
            "strict catalog parity failed; missing upstream non-hook component(s): "
            + ", ".join(detected_gaps)
        )

    return fatal_errors, policy_errors, stale_gaps, detected_gaps


def make_handler(directory: Path) -> type[http.server.SimpleHTTPRequestHandler]:
    class QuietHandler(http.server.SimpleHTTPRequestHandler):
        def __init__(self, *args: Any, **kwargs: Any) -> None:
            super().__init__(*args, directory=str(directory), **kwargs)

        def log_message(self, format: str, *args: Any) -> None:
            pass

    return QuietHandler


def run_browser_sweep(
    selected: list[dict[str, str]],
    dist_dir: Path,
    timeout_ms: int,
) -> dict[str, Any]:
    try:
        from playwright.sync_api import sync_playwright
    except ImportError as exc:
        raise SystemExit(
            "error: Python Playwright is required for scripts/parity-check "
            "(install with `pip install playwright && playwright install chromium`)."
        ) from exc

    httpd = socketserver.ThreadingTCPServer(("127.0.0.1", 0), make_handler(dist_dir))
    port = httpd.server_address[1]
    thread = threading.Thread(target=httpd.serve_forever, daemon=True)
    thread.start()

    results: dict[str, Any] = {}
    executable = os.environ.get("CHROMIUM") or None
    try:
        with sync_playwright() as pw:
            browser = pw.chromium.launch(executable_path=executable)
            ctx = browser.new_context(viewport={"width": 1280, "height": 900})
            page = ctx.new_page()
            for idx, item in enumerate(selected, 1):
                slug = item["slug"]
                page_errors: list[str] = []

                def on_err(err: Any, bucket: list[str] = page_errors) -> None:
                    bucket.append(str(err))

                page.on("pageerror", on_err)
                try:
                    page.goto(
                        f"http://127.0.0.1:{port}/{item['raw_slug']}",
                        wait_until="domcontentloaded",
                        timeout=timeout_ms,
                    )
                    page.wait_for_selector(
                        "#status[data-state='ready'], #status[data-state='failed']",
                        timeout=timeout_ms,
                    )
                    time.sleep(0.10)
                    page.evaluate(
                        "document.documentElement.dataset.mode = 'light';"
                        "window.dispatchEvent(new Event('astryx-appearance-change'));"
                    )
                    time.sleep(0.06)
                    light = page.evaluate(PROBE_JS)

                    page.evaluate(
                        "document.documentElement.dataset.mode = 'dark';"
                        "window.dispatchEvent(new Event('astryx-appearance-change'));"
                    )
                    time.sleep(0.10)
                    dark = page.evaluate(PROBE_JS)

                    results[slug] = {
                        "id": item["id"],
                        "slug": slug,
                        "pageErrors": page_errors,
                        "light": light,
                        "dark": dark,
                    }
                except Exception as exc:  # noqa: BLE001
                    results[slug] = {
                        "id": item["id"],
                        "slug": slug,
                        "exception": str(exc),
                        "pageErrors": page_errors,
                    }
                finally:
                    page.remove_listener("pageerror", on_err)
                if len(selected) > 10 and (idx % 20 == 0 or idx == len(selected)):
                    print(f"  swept {idx}/{len(selected)} pages...", flush=True)
            browser.close()
    finally:
        httpd.shutdown()
        httpd.server_close()
    return results


def parse_args(argv: list[str]) -> argparse.Namespace:
    parser = argparse.ArgumentParser(
        prog="scripts/parity-check",
        description="Run headless Chromium parity checks against built Astryx NSH docs pages.",
    )
    parser.add_argument(
        "--dist",
        type=Path,
        default=DEFAULT_DIST,
        help="Path to built docs dist/ directory (default: dist).",
    )
    parser.add_argument(
        "--baseline",
        type=Path,
        default=DEFAULT_BASELINE,
        help="Path to parity-baseline.json (default: scripts/parity-baseline.json).",
    )
    parser.add_argument(
        "--components",
        type=str,
        default=None,
        help="Comma-separated catalog slugs or component IDs to sweep (e.g. button,switch).",
    )
    parser.add_argument(
        "--strict",
        action="store_true",
        help="Fail on ANY violation in swept components (ignores baseline allowlists).",
    )
    parser.add_argument(
        "--update-baseline",
        action="store_true",
        help="Update parity-baseline.json with measured results for the swept scope.",
    )
    parser.add_argument(
        "--upstream",
        type=Path,
        default=None,
        help="Optional path to upstream meta/astryx checkout for live catalog comparison.",
    )
    parser.add_argument(
        "--timeout-ms",
        type=int,
        default=15000,
        help="Per-page navigation/ready timeout in milliseconds (default: 15000).",
    )
    parser.add_argument(
        "--interactive",
        action="store_true",
        help="Also run live interactive behavior, Neutral style, and real animation parity checks.",
    )
    parser.add_argument(
        "--json-out",
        type=Path,
        default=None,
        help="Optional path to write full JSON sweep diagnostics.",
    )
    return parser.parse_args(argv)


def main(argv: list[str]) -> int:
    args = parse_args(argv)
    if not args.dist.is_dir():
        print(
            f"error: built docs directory not found at {args.dist}. "
            "Build it first with `./scripts/site`.",
            file=sys.stderr,
        )
        return 2

    catalog = load_catalog()
    selected = filter_catalog(catalog, args.components)
    scoped = args.components is not None
    baseline = load_baseline(args.baseline)

    catalog_fatal_errors, catalog_policy_errors, stale_gaps, detected_gaps = (
        check_catalog_parity(
            catalog=catalog,
            selected=selected,
            dist_dir=args.dist,
            baseline=baseline,
            upstream_dir=args.upstream,
            strict=args.strict,
            scoped=scoped,
        )
    )

    print(
        f"==> parity-check: sweeping {len(selected)}/{len(catalog)} page(s) "
        f"from {args.dist}"
        + (" [strict]" if args.strict else "")
    )
    results = run_browser_sweep(selected, args.dist, args.timeout_ms)

    if args.json_out is not None:
        args.json_out.parent.mkdir(parents=True, exist_ok=True)
        args.json_out.write_text(json.dumps(results, indent=2) + "\n", encoding="utf-8")

    page_err_slugs: list[str] = []
    dark_black_slugs: list[str] = []
    no_pointer_slugs: list[str] = []
    focusable_opt_slugs: list[str] = []

    for slug, entry in sorted(results.items()):
        light = entry.get("light") or {}
        dark = entry.get("dark") or {}
        has_err = (
            bool(entry.get("pageErrors"))
            or bool(entry.get("exception"))
            or bool(light.get("missingStage"))
            or bool(dark.get("missingStage"))
            or bool(light.get("errText"))
            or bool(dark.get("errText"))
            or light.get("statusState") == "failed"
            or dark.get("statusState") == "failed"
        )
        if has_err:
            page_err_slugs.append(slug)
        if dark.get("darkBlackText"):
            dark_black_slugs.append(slug)
        if light.get("noPointer") or dark.get("noPointer"):
            no_pointer_slugs.append(slug)
        if light.get("focusableOptions") or dark.get("focusableOptions"):
            focusable_opt_slugs.append(slug)

    if args.update_baseline:
        if page_err_slugs or catalog_fatal_errors:
            if page_err_slugs:
                print(
                    f"error: refusing to update baseline while page/WASM errors exist: {page_err_slugs}",
                    file=sys.stderr,
                )
            for err in catalog_fatal_errors:
                print(
                    f"error: refusing to update baseline: {err}",
                    file=sys.stderr,
                )
            return 1
        swept_set = {item["slug"] for item in selected}
        for key, measured in (
            ("darkBlackText", dark_black_slugs),
            ("noPointer", no_pointer_slugs),
            ("focusableOptions", focusable_opt_slugs),
        ):
            kept = [s for s in baseline[key] if s not in swept_set]
            baseline[key] = sorted(set(kept) | set(measured))
        baseline["upstreamNonHookCatalogGaps"] = sorted(
            set(detected_gaps) - set(stale_gaps)
        )
        save_baseline(args.baseline, baseline)
        print(f"Updated baseline at {args.baseline}")
        # Re-evaluate catalog policy against the newly saved baseline.
        catalog_fatal_errors, catalog_policy_errors, stale_gaps, detected_gaps = (
            check_catalog_parity(
                catalog=catalog,
                selected=selected,
                dist_dir=args.dist,
                baseline=baseline,
                upstream_dir=args.upstream,
                strict=args.strict,
                scoped=scoped,
            )
        )

    failures: list[str] = list(catalog_fatal_errors) + list(catalog_policy_errors)
    if page_err_slugs:
        failures.append(f"page/WASM errors ({len(page_err_slugs)}): {', '.join(page_err_slugs)}")

    def evaluate_category(name: str, measured: list[str]) -> tuple[list[str], list[str]]:
        if args.strict:
            return measured, []
        allowed = set(baseline[name])
        swept = {item["slug"] for item in selected}
        regressions = [s for s in measured if s not in allowed]
        fixed = sorted((allowed & swept) - set(measured))
        return regressions, fixed

    fixed_summary: dict[str, list[str]] = {}
    for category, measured in (
        ("darkBlackText", dark_black_slugs),
        ("noPointer", no_pointer_slugs),
        ("focusableOptions", focusable_opt_slugs),
    ):
        regressions, fixed = evaluate_category(category, measured)
        if regressions:
            failures.append(
                f"{category} regressions ({len(regressions)}): {', '.join(regressions)}"
            )
        if fixed:
            fixed_summary[category] = fixed

    print(
        f"Summary: swept={len(selected)} errors={len(page_err_slugs)} "
        f"darkBlackText={len(dark_black_slugs)} noPointer={len(no_pointer_slugs)} "
        f"focusableOptions={len(focusable_opt_slugs)} "
        f"upstreamCatalogGaps={len(detected_gaps)}"
    )

    if fixed_summary:
        for category, slugs in fixed_summary.items():
            print(
                f"  note: {category} fixed since baseline ({len(slugs)}): "
                f"{', '.join(slugs)} — run with --update-baseline to shrink baseline"
            )
    if stale_gaps:
        print(
            f"  note: upstreamNonHookCatalogGaps now implemented ({len(stale_gaps)}): "
            f"{', '.join(stale_gaps)} — run with --update-baseline to shrink baseline"
        )

    if failures:
        print("FAILED:", file=sys.stderr)
        for line in failures:
            print(f"  - {line}", file=sys.stderr)
        return 1

    if args.interactive:
        from interactive_parity_check import run_interactive_suite

        print(f"==> parity-check: running live interactive behavior, style & animation checks on {args.dist}")
        report = run_interactive_suite(args.dist, timeout_ms=max(args.timeout_ms, 20000))
        print(f"Interactive Summary: passed={len(report.passed)} failed={len(report.failed)}")
        if report.failed:
            print("FAILED (interactive):", file=sys.stderr)
            for name, detail in report.failed:
                print(f"  - [{name}] {detail}", file=sys.stderr)
            return 1

    print("PASSED: parity check clean against policy.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
