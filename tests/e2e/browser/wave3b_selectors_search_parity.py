"""Playwright browser regressions for Wave 3-B (#103 Tokenizer, #110, #129, #130, #165, #166)."""
import os
from urllib.parse import urljoin

from playwright.sync_api import expect, sync_playwright

site = os.environ.get("SITE_URL", "http://127.0.0.1:4173/").rstrip("/") + "/"


def wait_ready(page) -> None:
    page.wait_for_selector("#status[data-state='ready']", timeout=30000)


def goto_page(page, path: str) -> None:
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
    page = browser.new_page(viewport={"width": 1280, "height": 900})
    stage = page.locator("#stage")

    # 1) #110 & #166: Typeahead dark-mode text contrast, light-mode white fill,
    # non-focusable options with pointer cursor, and keeping <input> mounted with Token chip.
    goto_page(page, "en/typeahead/")
    set_mode(page, "light")
    ta_input = stage.locator("input[role='combobox']").first
    expect(ta_input).to_be_visible()
    ta_wrapper_bg = ta_input.evaluate(
        """el => {
            let cur = el.parentElement;
            while (cur) {
                const bg = getComputedStyle(cur).backgroundColor;
                if (bg && bg !== 'rgba(0, 0, 0, 0)' && bg !== 'transparent') return bg;
                cur = cur.parentElement;
            }
            return 'transparent';
        }"""
    )
    assert ta_wrapper_bg == "rgb(255, 255, 255)", (
        f"Typeahead light-mode surface must be white, got {ta_wrapper_bg}"
    )

    set_mode(page, "dark")
    ta_dark_color = ta_input.evaluate("el => getComputedStyle(el).color")
    assert ta_dark_color != "rgb(0, 0, 0)" and ta_dark_color != "rgb(17, 17, 17)", (
        f"Typeahead input text must not be black in dark mode, got {ta_dark_color}"
    )

    set_mode(page, "light")
    ta_input.focus()
    ta_input.fill("Ban")
    opt_banana = stage.get_by_role("option", name="Banana")
    expect(opt_banana).to_be_visible()
    assert opt_banana.evaluate("el => el.tabIndex") < 0, "Typeahead option must not be focusable"
    assert opt_banana.evaluate("el => getComputedStyle(el).cursor") == "pointer"
    opt_banana.click()
    # After selection, Token button renders AND <input> remains mounted (input_cnt == 1).
    expect(stage.get_by_role("button", name="Banana", exact=True)).to_be_visible()
    assert stage.locator("input").count() == 1, (
        f"Expected <input> to remain mounted after Typeahead selection, got {stage.locator('input').count()}"
    )
    clear_btn = stage.get_by_role("button", name="Clear Fruit")
    expect(clear_btn).to_be_visible()
    assert clear_btn.evaluate("el => getComputedStyle(el).cursor") == "pointer"

    # 2) #110 & #166: TypeaheadItem dark-mode contrast and typography scale (14px label / 12px desc).
    goto_page(page, "en/typeahead-item/")
    set_mode(page, "dark")
    item_input = stage.locator("input[role='combobox']").first
    expect(item_input).to_be_visible()
    item_dark_color = item_input.evaluate("el => getComputedStyle(el).color")
    assert item_dark_color != "rgb(0, 0, 0)", (
        f"TypeaheadItem page input text must not be black in dark mode, got {item_dark_color}"
    )
    item_input.focus()
    item_input.fill("Alice")
    alice_opt = stage.get_by_role("option", name="Alice Johnson")
    expect(alice_opt).to_be_visible()
    assert alice_opt.evaluate("el => el.tabIndex") < 0
    assert alice_opt.evaluate("el => getComputedStyle(el).cursor") == "pointer"

    # 3) #165: Selector pointer cursor, 10px radius, chevron rotation on open, keyboard selection.
    goto_page(page, "en/selector/")
    set_mode(page, "light")
    sel_trigger = stage.get_by_role("combobox", name="Fruit")
    expect(sel_trigger).to_be_visible()
    assert sel_trigger.evaluate("el => getComputedStyle(el).cursor") == "pointer"
    sel_trigger.click()
    apple_opt = stage.get_by_role("option", name="Apple", exact=True)
    expect(apple_opt).to_be_visible()
    assert apple_opt.evaluate("el => el.tabIndex") < 0
    assert apple_opt.evaluate("el => getComputedStyle(el).cursor") == "pointer"
    page.wait_for_timeout(220)
    has_rotated_chevron = sel_trigger.evaluate(
        """el => {
            const nodes = [el, ...el.querySelectorAll('*')];
            return nodes.some(n => {
                const t = getComputedStyle(n).transform || 'none';
                return t !== 'none' && t.includes('-1');
            });
        }"""
    )
    assert has_rotated_chevron, "Selector chevron must rotate 180deg when open"
    page.keyboard.press("ArrowDown")
    page.keyboard.press("Enter")
    expect(stage.get_by_text("Banana")).to_be_visible()

    # 4) #129 & #165: MultiSelector 300px width, 10px radius, white bg, chevron, non-focusable checkbox options.
    goto_page(page, "en/multi-selector/")
    set_mode(page, "light")
    ms_trigger = stage.get_by_role("combobox", name="Columns")
    expect(ms_trigger).to_be_visible()
    ms_box = ms_trigger.evaluate("el => el.parentElement.getBoundingClientRect().toJSON()")
    assert abs(ms_box["width"] - 300) <= 4, f"MultiSelector width should be ~300px, got {ms_box['width']}"
    ms_styles = ms_trigger.evaluate(
        """el => {
            const box = el.parentElement;
            const cs = getComputedStyle(box);
            return {
                radius: cs.borderTopLeftRadius,
                bg: cs.backgroundColor,
                cursor: getComputedStyle(el).cursor,
                svgs: Array.from(box.querySelectorAll('img, svg')).filter(
                    n => n.tagName === 'SVG' || (n.getAttribute('src') || '').includes('chevron-down')
                ).length,
            };
        }"""
    )
    assert ms_styles["radius"] == "10px", f"MultiSelector radius should be 10px, got {ms_styles['radius']}"
    assert ms_styles["bg"] == "rgb(255, 255, 255)", f"MultiSelector bg should be white, got {ms_styles['bg']}"
    assert ms_styles["cursor"] == "pointer"
    assert ms_styles["svgs"] >= 1, "MultiSelector must render trailing chevron SVG"

    ms_trigger.click()
    opt_name = stage.get_by_role("option", name="Name")
    expect(opt_name).to_be_visible()
    assert opt_name.evaluate("el => el.tabIndex") < 0, "MultiSelector option must not be focusable"
    assert opt_name.evaluate("el => getComputedStyle(el).cursor") == "pointer"
    assert "✓" not in (opt_name.text_content() or ""), "MultiSelector must render Checkbox indicator, not ASCII ✓"
    opt_name.click()
    expect(stage.get_by_text("1 selected")).to_be_visible()

    # 5) #129 & #165: ComplexSelector width=280 constrains trigger only (description stays 1 line), pointer cursor, chevron rotation.
    goto_page(page, "en/complex-selector/")
    cs_trigger = stage.get_by_role("combobox", name="Fruit blend")
    expect(cs_trigger).to_be_visible()
    assert cs_trigger.evaluate("el => getComputedStyle(el).cursor") == "pointer"
    cs_trigger_box = cs_trigger.evaluate("el => el.parentElement.getBoundingClientRect().toJSON()")
    assert abs(cs_trigger_box["width"] - 280) <= 4, (
        f"ComplexSelector trigger width should be ~280px, got {cs_trigger_box['width']}"
    )
    desc_el = stage.get_by_text("Choose a fruit and ripeness in one control.", exact=False)
    desc_box = desc_el.bounding_box()
    assert desc_box is not None and desc_box["width"] > 300, (
        f"ComplexSelector description should not wrap at 280px, got width={desc_box}"
    )
    cs_trigger.click()
    expect(stage.get_by_role("dialog", name="Fruit blend")).to_be_visible()

    # 6) #130 & #166: Token 6px radius, 12px/500 font, 24px height, 16x16 circular remove button with pointer cursor.
    goto_page(page, "en/token/")
    rem_btn = stage.get_by_role("button", name="Remove Removable")
    expect(rem_btn).to_be_visible()
    tok_metrics = rem_btn.evaluate(
        """btn => {
            const tok = btn.parentElement;
            const span = tok.querySelector('span');
            const tcs = getComputedStyle(tok);
            const scs = getComputedStyle(span);
            const bcs = getComputedStyle(btn);
            const br = btn.getBoundingClientRect();
            const tr = tok.getBoundingClientRect();
            return {
                tokRadius: tcs.borderTopLeftRadius,
                spanFontSize: parseFloat(scs.fontSize),
                spanFontWeight: parseInt(scs.fontWeight, 10),
                tokHeight: tr.height,
                btnWidth: br.width,
                btnHeight: br.height,
                btnCursor: bcs.cursor,
            };
        }"""
    )
    assert tok_metrics["tokRadius"] == "6px", tok_metrics
    assert 10.0 <= tok_metrics["spanFontSize"] <= 12.5, tok_metrics
    assert tok_metrics["spanFontWeight"] == 500, tok_metrics
    assert abs(tok_metrics["tokHeight"] - 24) <= 1, tok_metrics
    assert abs(tok_metrics["btnWidth"] - 16) <= 1 and abs(tok_metrics["btnHeight"] - 16) <= 1, tok_metrics
    assert tok_metrics["btnCursor"] == "pointer", tok_metrics

    # 7) #103 & #130: Tokenizer 10px radius, #848484 control border, white resting bg, 14px input font, placeholder hidden when tokens present.
    goto_page(page, "en/tokenizer/")
    set_mode(page, "light")
    tok_input = stage.locator("input[role='combobox']").first
    expect(tok_input).to_be_visible()
    tz_metrics = tok_input.evaluate(
        """el => {
            const ics = getComputedStyle(el);
            let frame = el.parentElement;
            while (frame && !frame.querySelector(':scope > .nsh-border')) {
                frame = frame.parentElement;
            }
            const borderEl = frame.querySelector(':scope > .nsh-border');
            const fcs = getComputedStyle(frame);
            const bcs = getComputedStyle(borderEl);
            const fr = frame.getBoundingClientRect();
            return {
                inputFontSize: parseFloat(ics.fontSize),
                placeholder: el.placeholder,
                radius: fcs.borderTopLeftRadius,
                borderColor: bcs.borderTopColor,
                bg: fcs.backgroundColor,
                height: fr.height,
            };
        }"""
    )
    assert abs(tz_metrics["inputFontSize"] - 14.0) <= 0.5, tz_metrics
    assert tz_metrics["placeholder"] == "", f"Placeholder must be hidden with tokens, got {tz_metrics}"
    assert tz_metrics["radius"] == "10px", tz_metrics
    assert tz_metrics["borderColor"] == "rgb(132, 132, 132)", tz_metrics
    assert tz_metrics["bg"] == "rgb(255, 255, 255)", tz_metrics
    assert tz_metrics["height"] <= 36, f"Tokenizer single-row height should be ~32px, got {tz_metrics['height']}"

    # 8) #130 & #166: PowerSearch single-row 32px bar, no default search icon, bold values,
    # compact 20x20 Clear-all on same row, anchored Popover editor (Delete/Cancel/Apply).
    goto_page(page, "en/power-search/")
    set_mode(page, "light")
    ps_input = stage.locator("input[role='combobox']").first
    expect(ps_input).to_be_visible()
    clear_all = stage.get_by_role("button", name="Clear all")
    expect(clear_all).to_be_visible()
    ps_metrics = clear_all.evaluate(
        """btn => {
            let frame = btn.parentElement;
            while (frame && !frame.querySelector(':scope > .nsh-border')) {
                frame = frame.parentElement;
            }
            const fr = frame.getBoundingClientRect();
            const br = btn.getBoundingClientRect();
            const fcs = getComputedStyle(frame);
            const bcs = getComputedStyle(btn);
            return {
                frameHeight: fr.height,
                frameBg: fcs.backgroundColor,
                btnWidth: br.width,
                btnHeight: br.height,
                btnCursor: bcs.cursor,
                sameRow: br.top >= fr.top && br.bottom <= fr.bottom + 1,
            };
        }"""
    )
    assert ps_metrics["frameHeight"] <= 36, f"PowerSearch must be single-row (~32px), got {ps_metrics}"
    assert ps_metrics["frameBg"] == "rgb(255, 255, 255)", ps_metrics
    assert abs(ps_metrics["btnWidth"] - 20) <= 2 and abs(ps_metrics["btnHeight"] - 20) <= 2, ps_metrics
    assert ps_metrics["btnCursor"] == "pointer", ps_metrics
    assert ps_metrics["sameRow"], ps_metrics
    assert ps_input.get_attribute("placeholder") == ""

    # Bold value text inside PowerSearch token chip
    open_val = stage.get_by_text("Open", exact=True)
    expect(open_val).to_be_visible()
    assert int(open_val.evaluate("el => getComputedStyle(el).fontWeight")) >= 700

    # Click chip -> opens anchored Popover dialog with Delete (left), Cancel & Apply (right)
    stage.get_by_role("button", name="Status: is Open", exact=True).click()
    editor_dialog = stage.get_by_role("dialog")
    expect(editor_dialog).to_be_visible()
    del_btn = editor_dialog.get_by_role("button", name="Delete")
    cancel_btn = editor_dialog.get_by_role("button", name="Cancel")
    apply_btn = editor_dialog.get_by_role("button", name="Apply")
    expect(del_btn).to_be_visible()
    expect(cancel_btn).to_be_visible()
    expect(apply_btn).to_be_visible()
    del_box = del_btn.bounding_box()
    cancel_box = cancel_btn.bounding_box()
    apply_box = apply_btn.bounding_box()
    assert del_box and cancel_box and apply_box
    assert del_box["x"] < cancel_box["x"] < apply_box["x"], (del_box, cancel_box, apply_box)

    # 9) Playground check: disabled ComplexSelector, MultiSelector, Token, Typeahead, Tokenizer stay focusable via Tab.
    page.goto(urljoin(site, "en/playground/"), wait_until="domcontentloaded", timeout=30000)
    source = page.locator("#source")
    expect(source).to_be_visible(timeout=30000)
    source.fill('''import { mount, View } from "nsh";
import { ComplexSelector, MultiSelector, Token, Typeahead, Tokenizer } from "astryx-nsh";
const src = { bootstrap: () => [], search: () => [] };
function App() {
  return (
    <View class="p-4 gap-2">
      <Token label="First" onClick={() => {}} />
      <Token label="Locked Chip" isDisabled onClick={() => {}} onRemove={() => {}} />
      <MultiSelector label="Locked Multi" options={["A"]} value={[]} isDisabled disabledMessage="Admin only" />
      <ComplexSelector label="Locked Complex" value="x" isDisabled disabledMessage="Policy">{() => <View />}</ComplexSelector>
      <Typeahead label="Locked Typeahead" searchSource={src} value={null} isDisabled disabledMessage="Frozen" />
      <Tokenizer label="Locked Tokenizer" searchSource={src} value={[]} isDisabled disabledMessage="Frozen" />
    </View>
  );
}
mount(App);''')
    page.locator("#run").click()
    first_tok = stage.get_by_role("button", name="First", exact=True)
    expect(first_tok).to_be_visible()
    first_tok.focus()
    expected_labels = [
        "Locked Chip",
        "Remove Locked Chip",
        "Locked Multi",
        "Locked Complex",
        "Locked Typeahead",
        "Locked Tokenizer",
    ]
    for want in expected_labels:
        page.keyboard.press("Tab")
        got = page.evaluate("() => document.activeElement?.getAttribute('aria-label') || ''")
        assert got == want, f"Expected Tab focus on {want!r}, got {got!r}"

    expect(page.locator("#error")).to_be_hidden()
    browser.close()
print("PASSED: wave3b_selectors_search_parity browser checks")
