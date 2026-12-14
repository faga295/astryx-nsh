import html as html_lib
import json
import os
import re
from pathlib import Path
from urllib.parse import urljoin

from playwright.sync_api import expect, sync_playwright

site = os.environ.get("SITE_URL", "http://127.0.0.1:4173/").rstrip("/") + "/"
repo_root = Path(__file__).resolve().parents[3]
dist_dir = Path(os.environ.get("DIST_DIR", str(repo_root / "dist")))

NEW_SLUGS = [
    "chat-composer-drawer",
    "chat-composer-input",
    "chat-composer-token-element",
    "chat-layout-scroll-button",
    "chat-message-bubble",
    "chat-message-list",
    "chat-send-button",
    "chat-tokenized-text",
    "avatar-group-overflow",
    "avatar-status-dot",
    "list-item",
    "metadata-list-item",
    "step",
    "table-body",
    "table-cell",
    "table-footer",
    "table-header",
    "table-header-cell",
    "table-row",
    "tab",
    "tab-menu",
    "checkbox-list-item",
    "radio-list-item",
    "field-label",
    "input-group-text",
    "check-indicator",
    "checkbox-indicator",
    "radio-indicator",
    "segmented-control-item",
    "selector-option",
    "base-typeahead",
    "layer-provider",
    "layer-depth-provider",
    "link-provider",
]


def verify_api_exports():
    manifest = json.loads((repo_root / "nsh.json").read_text())["exports"]
    cache = {}

    def exported_names(spec: str) -> set[str]:
        if spec not in cache:
            src = (repo_root / manifest[spec]).read_text()
            names: set[str] = set()
            for m in re.finditer(
                r"export\s+(?:declare\s+)?(?:interface|type|function|const|class|enum)\s+([A-Za-z0-9_]+)",
                src,
            ):
                names.add(m.group(1))
            for m in re.finditer(r"export\s+(?:type\s+)?\{([^}]+)\}", src, re.S):
                for part in m.group(1).split(","):
                    part = re.sub(r"//.*", "", part).strip()
                    if not part:
                        continue
                    part = re.sub(r"^type\s+", "", part).strip()
                    names.add(part.split(" as ")[-1].strip() if " as " in part else part)
            cache[spec] = names
        return cache[spec]

    total_type_cards = 0
    for slug in NEW_SLUGS:
        doc = (dist_dir / "en" / slug / "index.html").read_text()
        bar = re.search(r'<div class="import-bar">(.*?)</div>\s*<div id="preview"', doc, re.S)
        assert bar, f"{slug}: missing import bar"
        tsx_imp = html_lib.unescape(
            re.findall(r'data-lang-panel="tsx".*?data-copy-text="([^"]+)"', bar.group(1), re.S)[0]
        )
        spec = re.search(r'from "([^"]+)"', tsx_imp).group(1)
        real_exports = exported_names(spec)
        for iface in re.findall(
            r'class="api-iface-title"><span class="api-iface-kind">interface</span>\s*([^<]+)<',
            doc,
        ):
            assert iface.strip() in real_exports, f"{slug}: interface {iface.strip()} not exported from {spec}"
        for card_type in re.findall(
            r'<span class="code-card-title">(?:interface|type)\s+([^<]+)</span>',
            doc,
        ):
            total_type_cards += 1
            assert card_type.strip() in real_exports, f"{slug}: type {card_type.strip()} not exported from {spec}"
        assert 'class="props-table"' in doc, f"{slug}: missing props table"

    assert total_type_cards >= 40, f"Expected >= 40 related type cards checked, got {total_type_cards}"
    bt_doc = html_lib.unescape((dist_dir / "en" / "base-typeahead" / "index.html").read_text())
    assert 'import { BaseTypeahead } from "astryx-nsh";' in bt_doc


verify_api_exports()

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.environ.get("CHROMIUM") or None)
    page = browser.new_page(viewport={"width": 1280, "height": 900})
    stage = page.locator("#stage")

    # 1. ChatComposerInput: stable focus/DOM, Enter submit, ArrowUp recall, @ trigger menu
    page.goto(urljoin(site, "en/chat-composer-input/"), wait_until="domcontentloaded")
    expect(stage.locator("textarea").first).to_be_visible(timeout=20000)
    ta = stage.locator("textarea").first
    ta.evaluate("el => window.__origTa = el")
    ta.click()
    ta.type("hello world", delay=20)
    assert page.evaluate("document.querySelector('#stage textarea') === window.__origTa")
    assert page.evaluate("document.activeElement === window.__origTa")
    assert "Serialized draft: hello world" in stage.inner_text()
    page.keyboard.press("Enter")
    expect(stage.get_by_text("Sent: hello world")).to_be_visible(timeout=5000)
    page.keyboard.press("ArrowUp")
    expect(stage.get_by_text("Serialized draft: hello world")).to_be_visible(timeout=5000)
    ta.fill("")
    ta.type("@a", delay=30)
    expect(page.get_by_role("option", name="Alex Chen")).to_be_visible(timeout=5000)

    # 2. LayerDepthProvider: nested inner mount + real shouldDismissOnCloseRequest depth ordering
    page.goto(urljoin(site, "en/layer-depth-provider/"), wait_until="domcontentloaded")
    expect(stage.get_by_text("Outer custom layer", exact=True)).to_be_visible(timeout=20000)
    stage.get_by_role("button", name="Open inner layer").click()
    expect(stage.get_by_text("Inner custom layer", exact=True)).to_be_visible(timeout=5000)
    stage.get_by_role("button", name="Dismiss topmost layer").click()
    expect(stage.get_by_text("Inner custom layer", exact=True)).to_be_hidden(timeout=5000)
    expect(stage.get_by_text("Outer custom layer", exact=True)).to_be_visible(timeout=5000)
    expect(stage.get_by_text("Last dismissed: Inner custom layer (Depth 1)", exact=True)).to_be_visible(timeout=5000)
    stage.get_by_role("button", name="Dismiss topmost layer").click()
    expect(stage.get_by_text("Outer custom layer", exact=True)).to_be_hidden(timeout=5000)
    expect(stage.get_by_text("Last dismissed: Outer custom layer (Depth 0)", exact=True)).to_be_visible(timeout=5000)

    # 3. ListItem: reactive selected section text
    page.goto(urljoin(site, "en/list-item/"), wait_until="domcontentloaded")
    expect(stage.get_by_text("Selected section: notifications")).to_be_visible(timeout=20000)
    stage.get_by_role("button", name="Security").click()
    expect(stage.get_by_text("Selected section: security")).to_be_visible(timeout=5000)

    # 4. Legacy consolidated routes redirect cleanly without 404
    for old_path, expected_end in [
        ("indicator/", "/checkbox-indicator/"),
        ("en/indicator/", "/en/checkbox-indicator/"),
        ("layer/", "/layer-provider/"),
        ("en/layer/", "/en/layer-provider/"),
    ]:
        resp = page.goto(urljoin(site, old_path), wait_until="load")
        assert resp and resp.status == 200, f"{old_path} returned {resp.status if resp else None}"
        page.wait_for_url(f"**{expected_end}", timeout=5000)

    # 5. Dark mode contrast: zero black-on-dark text/inputs across all 34 new pages
    dark_page = browser.new_page(viewport={"width": 1280, "height": 900})
    dark_page.add_init_script("localStorage.setItem('appearance', 'dark');")
    for slug in NEW_SLUGS:
        dark_page.goto(urljoin(site, f"en/{slug}/"), wait_until="domcontentloaded")
        dark_page.wait_for_function(
            "() => document.querySelector('#status')?.dataset?.state === 'ready'", timeout=20000
        )
        dark_page.wait_for_timeout(100)
        bad = dark_page.evaluate(
            """() => {
            const stage = document.querySelector('#stage');
            const out = [];
            for (const el of stage.querySelectorAll('*')) {
                const cs = getComputedStyle(el);
                const hasText = Array.from(el.childNodes).some(n => n.nodeType === 3 && n.textContent.trim().length > 0);
                const isInput = el.tagName === 'INPUT' || el.tagName === 'TEXTAREA';
                if ((hasText || isInput) && cs.color === 'rgb(0, 0, 0)') {
                    let bg = cs.backgroundColor;
                    let p = el;
                    while (p && (bg === 'rgba(0, 0, 0, 0)' || bg === 'transparent')) {
                        p = p.parentElement;
                        if (p) bg = getComputedStyle(p).backgroundColor;
                    }
                    const m = bg.match(/rgba?\\((\\d+),\\s*(\\d+),\\s*(\\d+)/);
                    const lum = m ? (0.299 * +m[1] + 0.587 * +m[2] + 0.114 * +m[3]) : 0;
                    if (lum < 128) {
                        out.push({ tag: el.tagName, text: (isInput ? el.value : el.textContent).trim().slice(0, 40), color: cs.color, bg });
                    }
                }
            }
            return out;
        }"""
        )
        assert not bad, f"{slug} has dark-mode black-on-dark elements: {bad}"

    browser.close()
    print("catalog_part2 browser e2e passed (API exports + interactive + redirects + 34/34 dark mode)")
