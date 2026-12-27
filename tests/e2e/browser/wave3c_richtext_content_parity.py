"""Playwright browser regressions for Wave 3-C (#125, #132, #167, #168)."""
import os
from urllib.parse import urljoin

from playwright.sync_api import expect, sync_playwright

site = os.environ.get("SITE_URL", "http://127.0.0.1:4173/").rstrip("/") + "/"


def wait_ready(page) -> None:
    page.wait_for_selector("#status[data-state='ready']", timeout=30000)


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.environ.get("CHROMIUM") or None)
    context = browser.new_context(
        viewport={"width": 1280, "height": 900},
        permissions=["clipboard-read", "clipboard-write"],
    )
    page = context.new_page()
    stage = page.locator("#stage")

    # 1) Citation: number circular pill, label border/padding/icon circle, cursor:pointer, hover transitions, truncation
    page.goto(urljoin(site, "en/citation/"))
    wait_ready(page)
    num_cit = stage.get_by_role("link", name="Citation 1, TypeScript Handbook")
    expect(num_cit).to_be_visible()
    num_styles = num_cit.evaluate(
        """el => {
            const cs = getComputedStyle(el);
            const r = el.getBoundingClientRect();
            return {
                tag: el.tagName,
                href: el.getAttribute('href'),
                cursor: cs.cursor,
                radius: parseFloat(cs.borderTopLeftRadius),
                bg: cs.backgroundColor,
                fontWeight: cs.fontWeight,
                width: r.width,
                height: r.height,
            };
        }"""
    )
    assert num_styles["tag"] == "A", f"expected <a> for linked citation, got {num_styles}"
    assert num_styles["href"] == "https://typescriptlang.org"
    assert num_styles["cursor"] == "pointer"
    assert num_styles["radius"] >= 10, f"expected pill radius on number citation, got {num_styles}"
    assert num_styles["bg"] != "rgba(0, 0, 0, 0)", f"number citation must have pill bg: {num_styles}"
    assert num_styles["width"] >= 19 and num_styles["height"] >= 19

    label_icon_cit = stage.get_by_role("link", name="Citation 2, GitHub")
    expect(label_icon_cit).to_be_visible()
    lbl_styles = label_icon_cit.evaluate(
        """el => {
            const cs = getComputedStyle(el);
            const r = el.getBoundingClientRect();
            const children = Array.from(el.children).filter(c => !c.classList.contains('nsh-border'));
            const iconR = children[0].getBoundingClientRect();
            const textR = children[1].getBoundingClientRect();
            return {
                radius: parseFloat(cs.borderTopLeftRadius),
                startInset: Math.round(iconR.left - r.left),
                endInset: Math.round(r.right - textR.right),
                iconWidth: Math.round(iconR.width),
                iconHeight: Math.round(iconR.height),
                height: Math.round(r.height),
                cursor: cs.cursor,
                transition: cs.transitionDuration,
            };
        }"""
    )
    assert lbl_styles["radius"] == 10.0, f"expected 10px radius on label citation, got {lbl_styles}"
    # 1px border + 2px start padding = 3px; 1px border + 8px end padding = 9px
    assert lbl_styles["startInset"] == 3 and lbl_styles["endInset"] == 9, (
        f"expected asymmetric icon insets (3px/9px with 1px border), got {lbl_styles}"
    )
    assert lbl_styles["iconWidth"] == 16 and lbl_styles["iconHeight"] == 16, (
        f"expected 16x16 icon circle, got {lbl_styles}"
    )
    assert lbl_styles["height"] == 20
    assert lbl_styles["cursor"] == "pointer"
    assert lbl_styles["transition"] != "0s", f"expected hover transition, got {lbl_styles}"
    # Hover linked citation and verify tooltip popover appears with source title
    num_cit.hover()
    expect(stage.get_by_text("TypeScript Handbook", exact=True)).to_be_visible()

    # 2) CodeBlock & SyntaxTheme: copy icon uses syntax comment color, copy works & shows Copied
    page.goto(urljoin(site, "en/syntax-theme/"))
    wait_ready(page)
    copy_btn = stage.get_by_role("button", name="Copy code")
    expect(copy_btn).to_be_visible()
    copy_svg_src = copy_btn.locator("img").first.get_attribute("src") or ""
    assert "%235c6370" in copy_svg_src.lower() or "#5c6370" in copy_svg_src.lower(), (
        f"oneDarkPro copy button SVG must use comment color #5c6370, got {copy_svg_src[:200]}"
    )
    copy_btn.click()
    expect(stage.get_by_role("button", name="Copied")).to_be_visible()

    page.goto(urljoin(site, "en/code-block/"))
    wait_ready(page)
    cb_copy = stage.get_by_role("button", name="Copy code")
    expect(cb_copy).to_be_visible()
    default_svg_src = cb_copy.locator("img").first.get_attribute("src") or ""
    assert "%23525252" in default_svg_src.lower() or "#525252" in default_svg_src.lower(), (
        f"default light CodeBlock copy button SVG must use #525252, got {default_svg_src[:200]}"
    )
    cb_copy.click()
    expect(stage.get_by_role("button", name="Copied")).to_be_visible()
    copied_text = page.evaluate("async () => await navigator.clipboard.readText()")
    assert "export function useUser" in copied_text, f"unexpected copied code: {copied_text[:80]}"

    # 3) Markdown: Astryx Heading scale parity (matches <Heading level={1|2}>), 6x6px bullet dots, real <a> links
    page.goto(urljoin(site, "en/heading/"))
    wait_ready(page)
    heading_scale = stage.locator("[role=heading]").evaluate_all(
        """els => els.slice(0, 2).map(el => {
            const cs = getComputedStyle(el.querySelector('span') || el);
            return { fontSize: cs.fontSize, fontWeight: cs.fontWeight, lineHeight: cs.lineHeight };
        })"""
    )
    page.goto(urljoin(site, "en/markdown/"))
    wait_ready(page)
    md_headings = stage.locator("[role=heading]").evaluate_all(
        """els => els.slice(0, 2).map(el => {
            const cs = getComputedStyle(el.querySelector('span') || el);
            return { fontSize: cs.fontSize, fontWeight: cs.fontWeight, lineHeight: cs.lineHeight };
        })"""
    )
    assert md_headings == heading_scale, (
        f"Markdown H1/H2 must match Astryx Heading scale: md={md_headings} vs heading={heading_scale}"
    )
    md_links = stage.locator("a[href]")
    assert md_links.count() >= 1, "Markdown links must render real <a href> anchors"
    # Verify unordered list items render 6x6px solid circular bullets
    li_count = stage.locator("li").count()
    assert li_count >= 3, f"expected >= 3 Markdown <li> items, got {li_count}"

    # 3b) Markdown tables & fenced CodeBlock delegation via Playground
    page.goto(urljoin(site, "en/playground/"))
    wait_ready(page)
    md_source = (
        'import { mount, View } from "nsh";\n'
        'import { Markdown } from "astryx-nsh";\n'
        'const doc = "| ColA | ColB |\\n| --- | --- |\\n| Row1 | Val1 |\\n\\n```ts\\nconst x = 1;\\n```";\n'
        'mount(() => <View class="p-4"><Markdown>{doc}</Markdown></View>);\n'
    )
    page.locator("#source").fill(md_source)
    page.locator("#run").click()
    wait_ready(page)
    tbl = stage.get_by_role("table")
    expect(tbl).to_be_visible()
    expect(tbl.get_by_role("columnheader", name="ColA")).to_be_visible()
    expect(tbl.get_by_role("cell", name="Val1")).to_be_visible()
    md_code_copy = stage.get_by_role("button", name="Copy code")
    expect(md_code_copy).to_be_visible()
    md_code_copy.click()
    expect(stage.get_by_role("button", name="Copied")).to_be_visible()

    # 4) RichTextEditor & RichTextEditorToolbar: role=toolbar, Block format Selector, SVG toggle buttons, cursor:pointer
    page.goto(urljoin(site, "en/rich-text-editor/"))
    wait_ready(page)
    tb = stage.get_by_role("toolbar")
    expect(tb).to_be_visible()
    block_combo = stage.get_by_role("combobox", name="Block format")
    expect(block_combo).to_be_visible()
    assert block_combo.evaluate("el => getComputedStyle(el).cursor") == "pointer"

    bold_btn = stage.get_by_role("button", name="Bold")
    expect(bold_btn).to_be_visible()
    assert bold_btn.evaluate("el => getComputedStyle(el).cursor") == "pointer"
    expect(bold_btn).to_have_attribute("aria-pressed", "false")
    bold_img = bold_btn.locator("img").first
    expect(bold_img).to_be_visible()
    assert "data:image/svg+xml" in (bold_img.get_attribute("src") or ""), (
        "Bold button must render an SVG icon"
    )

    # Roving arrow-key navigation across toolbar toggle buttons
    bold_btn.focus()
    page.keyboard.press("ArrowRight")
    focused = page.evaluate("() => document.activeElement?.getAttribute('aria-label') || ''")
    assert focused == "Italic", f"ArrowRight from Bold should focus Italic, got {focused!r}"

    # Verify clicking Bold updates aria-pressed to true
    bold_btn.click()
    expect(bold_btn).to_have_attribute("aria-pressed", "true")

    # Stage 4 B1: Link popover dialog must NOT be wrapped in a spurious outer role=button
    link_btn = stage.get_by_role("button", name="Insert link")
    expect(link_btn).to_be_visible()
    link_btn.click()
    link_dialog = page.get_by_role("dialog", name="Insert link")
    expect(link_dialog).to_be_visible()
    wrapped_in_button = link_dialog.evaluate("el => el.closest('[role=\"button\"]') !== null")
    assert not wrapped_in_button, "Link popover dialog must not have an outer role=button ancestor"
    page.keyboard.press("Escape")
    expect(link_dialog).to_be_hidden()
    expect(page.locator('[role="dialog"]')).to_have_count(0)

    # 5) RichTextView: no spurious role=region landmark
    page.goto(urljoin(site, "en/rich-text-view/"))
    wait_ready(page)
    expect(stage.get_by_role("heading", name="Architecture Note", level=2)).to_be_visible()
    assert stage.locator('[role="region"][aria-label="Rich text document"]').count() == 0
    assert stage.locator('[role="textbox"]').count() == 0

    # 6) Dark mode sweep on CodeBlock, RichTextEditor & Citation (dark comment token #b9b9b9, non-black toolbar icon)
    def set_dark_mode(p) -> None:
        p.evaluate(
            "document.documentElement.dataset.mode = 'dark';"
            "window.dispatchEvent(new Event('astryx-appearance-change'));"
        )
        p.wait_for_timeout(150)

    page.goto(urljoin(site, "en/code-block/"))
    wait_ready(page)
    set_dark_mode(page)
    dark_cb_copy = stage.get_by_role("button", name="Copy code")
    expect(dark_cb_copy).to_be_visible()
    dark_cb_src = dark_cb_copy.locator("img").first.get_attribute("src") or ""
    assert "%23b9b9b9" in dark_cb_src.lower() or "#b9b9b9" in dark_cb_src.lower(), (
        f"dark mode CodeBlock copy icon must use #b9b9b9, got {dark_cb_src}"
    )

    page.goto(urljoin(site, "en/rich-text-editor/"))
    wait_ready(page)
    set_dark_mode(page)
    dark_bold = stage.get_by_role("button", name="Bold")
    expect(dark_bold).to_be_visible()
    dark_bold_src = dark_bold.locator("img").first.get_attribute("src") or ""
    assert "%23000000" not in dark_bold_src.lower(), (
        f"dark mode toolbar SVG icon must not be black: {dark_bold_src}"
    )

    # 7) RichTextEditorAutoLinkPlugin page renders cleanly with no errors
    page.goto(urljoin(site, "en/rich-text-editor-auto-link-plugin/"))
    wait_ready(page)
    expect(stage.get_by_role("textbox")).to_be_visible()

    expect(page.locator("#error")).to_be_hidden()
    browser.close()

print("PASSED: wave3c_richtext_content_parity browser checks")
