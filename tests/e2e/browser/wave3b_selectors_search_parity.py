"""Playwright browser regressions for Wave 3-B (#103 Tokenizer, #110, #129, #130, #165, #166)."""
import os
import re
from urllib.parse import urljoin

from playwright.sync_api import expect, sync_playwright

site = os.environ.get("SITE_URL", "http://127.0.0.1:4173/").rstrip("/") + "/"


def wait_ready(page) -> None:
    page.wait_for_selector("#status[data-state='ready']", timeout=30000)


def goto_page(page, path: str) -> None:
    page.wait_for_timeout(150)
    page.goto(urljoin(site, path), wait_until="load", timeout=30000)
    wait_ready(page)


def set_mode(page, mode: str) -> None:
    page.evaluate(
        f"document.documentElement.dataset.mode = '{mode}';"
        "window.dispatchEvent(new Event('astryx-appearance-change'));"
    )
    page.wait_for_timeout(80)


def run_playground(page, code: str) -> None:
    if page.url.rstrip("/").endswith("/en/playground"):
        page.goto("about:blank")
    page.goto(urljoin(site, "en/playground/"), wait_until="load", timeout=30000)
    source = page.locator("#source")
    expect(source).to_be_visible(timeout=30000)
    source.fill(code)
    page.locator("#run").click()
    expect(page.locator("#error")).to_be_hidden()


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.environ.get("CHROMIUM") or None)
    page = browser.new_page(viewport={"width": 1280, "height": 900})
    stage = page.locator("#stage")

    # 1) #110 & #166 + Stage 1 F2/W3B-P0-2: Typeahead dark-mode text contrast, light-mode white fill,
    # non-focusable options with pointer cursor, persistent <input> out of Tab order when Token shown,
    # focus handoff to Token on select, Backspace clearing, click-to-edit focus/selection, Escape back to Token.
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
    page.keyboard.press("Enter")

    banana_btn = stage.get_by_role("button", name="Banana", exact=True)
    expect(banana_btn).to_be_visible()
    assert stage.locator("input").count() == 1, (
        f"Expected <input> to remain mounted after Typeahead selection, got {stage.locator('input').count()}"
    )
    # Hidden input must be removed from Tab order and focus must transfer to the Token button.
    expect(banana_btn).to_be_focused()
    assert ta_input.evaluate("el => el.tabIndex") == -1, (
        f"Hidden Typeahead <input> must have tabIndex -1 while Token is shown, got {ta_input.evaluate('el => el.tabIndex')}"
    )
    # Clicking Token enters edit mode with focus on <input> and text selected; double Escape returns focus to Token.
    banana_btn.click()
    expect(ta_input).to_be_focused()
    edit_state = page.evaluate(
        "() => ({ tag: document.activeElement?.tagName, selStart: document.activeElement?.selectionStart, selEnd: document.activeElement?.selectionEnd })"
    )
    assert edit_state["selStart"] == 0 and edit_state["selEnd"] == len("Banana"), (
        f"Click on Typeahead Token must select all text, got {edit_state}"
    )
    page.keyboard.press("Escape")
    page.wait_for_timeout(120)
    page.keyboard.press("Escape")
    expect(banana_btn).to_be_visible()
    expect(banana_btn).to_be_focused()
    # Backspace on focused Token clears selection and focuses <input>.
    page.keyboard.press("Backspace")
    expect(banana_btn).to_be_hidden()
    expect(ta_input).to_be_focused()

    # Re-select and check clear button cursor.
    ta_input.fill("Ban")
    expect(opt_banana).to_be_visible()
    opt_banana.click()
    expect(banana_btn).to_be_visible()
    clear_btn = stage.get_by_role("button", name="Clear Fruit")
    expect(clear_btn).to_be_visible()
    assert clear_btn.evaluate("el => getComputedStyle(el).cursor") == "pointer"

    # 2) #110 & #166: TypeaheadItem dark-mode contrast and non-focusable options.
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

    # 3) #165 + Stage 1 F1/W3B-P1-3: Selector outer padding click, 0px popup alignment, 10px option radius,
    # rotating chevron, keyboard selection.
    goto_page(page, "en/selector/")
    set_mode(page, "light")
    sel_trigger = stage.get_by_role("combobox", name="Fruit")
    expect(sel_trigger).to_be_visible()
    assert sel_trigger.evaluate("el => getComputedStyle(el).cursor") == "pointer"
    sel_row_rect = sel_trigger.evaluate("el => el.parentElement.getBoundingClientRect().toJSON()")
    # Click 4px inside the outer left padding of select_row -> must open listbox!
    page.mouse.click(sel_row_rect["x"] + 4, sel_row_rect["y"] + sel_row_rect["height"] / 2)
    apple_opt = stage.get_by_role("option", name="Apple", exact=True)
    expect(apple_opt).to_be_visible()
    page.wait_for_timeout(240)
    assert apple_opt.evaluate("el => el.tabIndex") < 0
    assert apple_opt.evaluate("el => getComputedStyle(el).cursor") == "pointer"
    assert apple_opt.evaluate("el => getComputedStyle(el).borderTopLeftRadius") == "10px"
    popup_x = stage.get_by_role("listbox").evaluate(
        """lb => {
            let p = lb.parentElement;
            while (p && p.id !== 'stage' && getComputedStyle(p).boxShadow === 'none') p = p.parentElement;
            return (p && p.id !== 'stage' ? p : lb).getBoundingClientRect().x;
        }"""
    )
    assert abs(popup_x - sel_row_rect["x"]) <= 2, (
        f"Selector popup must align with outer select_row (row.x={sel_row_rect['x']}, popup.x={popup_x})"
    )
    page.wait_for_timeout(220)
    has_rotated_chevron = sel_trigger.evaluate(
        """el => {
            const box = el.parentElement;
            const nodes = [box, ...box.querySelectorAll('*')];
            return nodes.some(n => {
                const t = getComputedStyle(n).transform || 'none';
                return t !== 'none' && t.includes('-1');
            });
        }"""
    )
    assert has_rotated_chevron, "Selector chevron must rotate 180deg when open"
    page.keyboard.press("ArrowDown")
    page.keyboard.press("Enter")
    expect(stage.get_by_role("listbox")).to_be_hidden()
    expect(sel_trigger.get_by_text("Banana")).to_be_visible()

    # 4) #129 & #165 + Stage 1 F1/W3B-P1-3: MultiSelector 300px width, 10px radius, white bg,
    # clicking trailing chevron opens listbox, 10px option radius, real Checkbox indicator.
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
            const chev = Array.from(box.querySelectorAll('img, svg')).find(
                n => n.tagName === 'SVG' || (n.getAttribute('src') || '').includes('chevron-down')
            );
            return {
                radius: cs.borderTopLeftRadius,
                bg: cs.backgroundColor,
                cursor: getComputedStyle(el).cursor,
                chevRect: chev ? chev.getBoundingClientRect().toJSON() : null,
            };
        }"""
    )
    assert ms_styles["radius"] == "10px", f"MultiSelector radius should be 10px, got {ms_styles['radius']}"
    assert ms_styles["bg"] == "rgb(255, 255, 255)", f"MultiSelector bg should be white, got {ms_styles['bg']}"
    assert ms_styles["cursor"] == "pointer"
    assert ms_styles["chevRect"] is not None, "MultiSelector must render trailing chevron SVG"

    # Click directly on the trailing chevron icon -> must open listbox!
    cr = ms_styles["chevRect"]
    page.mouse.click(cr["x"] + cr["width"] / 2, cr["y"] + cr["height"] / 2)
    opt_name = stage.get_by_role("option", name="Name")
    expect(opt_name).to_be_visible()
    assert opt_name.evaluate("el => el.tabIndex") < 0, "MultiSelector option must not be focusable"
    assert opt_name.evaluate("el => getComputedStyle(el).cursor") == "pointer"
    assert opt_name.evaluate("el => getComputedStyle(el).borderTopLeftRadius") == "10px"
    assert "✓" not in (opt_name.text_content() or ""), "MultiSelector must render Checkbox indicator, not ASCII ✓"
    opt_name.click()
    expect(stage.get_by_text("1 selected")).to_be_visible()

    # 5) #129 & #165 + Stage 1 F1: ComplexSelector width=280 constrains trigger only, clicking chevron opens dialog.
    goto_page(page, "en/complex-selector/")
    cs_trigger = stage.get_by_role("combobox", name="Fruit blend")
    expect(cs_trigger).to_be_visible()
    assert cs_trigger.evaluate("el => getComputedStyle(el).cursor") == "pointer"
    cs_info = cs_trigger.evaluate(
        """el => {
            const box = el.parentElement;
            const chev = Array.from(box.querySelectorAll('img, svg')).find(
                n => n.tagName === 'SVG' || (n.getAttribute('src') || '').includes('chevron-down')
            );
            return {
                box: box.getBoundingClientRect().toJSON(),
                chev: chev ? chev.getBoundingClientRect().toJSON() : null,
            };
        }"""
    )
    assert abs(cs_info["box"]["width"] - 280) <= 4, (
        f"ComplexSelector trigger width should be ~280px, got {cs_info['box']['width']}"
    )
    assert cs_info["chev"] is not None
    desc_el = stage.get_by_text("Choose a fruit and ripeness in one control.", exact=False)
    desc_box = desc_el.bounding_box()
    assert desc_box is not None and desc_box["width"] > 300, (
        f"ComplexSelector description should not wrap at 280px, got width={desc_box}"
    )
    page.mouse.click(
        cs_info["chev"]["x"] + cs_info["chev"]["width"] / 2,
        cs_info["chev"]["y"] + cs_info["chev"]["height"] / 2,
    )
    expect(stage.get_by_role("dialog", name="Fruit blend")).to_be_visible()

    # 6) #130 & #166: Token 6px radius, 12px/500 font, 24px height, 16x16 circular remove button.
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
    assert 10.5 <= tok_metrics["spanFontSize"] <= 12.2, tok_metrics
    assert tok_metrics["spanFontWeight"] == 500, tok_metrics
    assert abs(tok_metrics["tokHeight"] - 24) <= 1, tok_metrics
    assert abs(tok_metrics["btnWidth"] - 16) <= 1 and abs(tok_metrics["btnHeight"] - 16) <= 1, tok_metrics
    assert tok_metrics["btnCursor"] == "pointer", tok_metrics

    # 7) #103 & #130: Tokenizer 10px radius, #848484 border, white resting bg, 14px input font, hidden placeholder.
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

    # 8) #130 & #166 + Stage 1 F5/W3B-P1-1: PowerSearch single-row 32px bar, bold values,
    # anchored Popover with horizontal Field/Operator/Value, styled Value TextInput + Enter submit,
    # Token aria-haspopup/aria-expanded, focus enter & restore, and chip remove/clear NOT opening listbox.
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

    open_val = stage.get_by_text("Open", exact=True)
    expect(open_val).to_be_visible()
    assert int(open_val.evaluate("el => getComputedStyle(el).fontWeight")) >= 700

    # Click Status chip -> opens anchored Popover dialog, sets aria-haspopup/aria-expanded, focuses dialog, Cancel restores focus.
    status_chip = stage.get_by_role("button", name="Status: is Open", exact=True)
    assert status_chip.get_attribute("aria-haspopup") is not None
    status_chip.click()
    editor_dialog = stage.get_by_role("dialog")
    expect(editor_dialog).to_be_visible()
    assert status_chip.get_attribute("aria-expanded") == "true"
    page.wait_for_timeout(100)
    assert page.evaluate("() => document.activeElement?.tagName") != "BODY", (
        "Opening PowerSearch Popover must move focus into dialog (not BODY)"
    )
    # Field and Operator selectors sit horizontally on the same row.
    field_box = editor_dialog.get_by_role("combobox", name="Field").bounding_box()
    op_box = editor_dialog.get_by_role("combobox", name="Operator").bounding_box()
    assert field_box and op_box and abs(field_box["y"] - op_box["y"]) <= 6, (
        f"Field and Operator must be horizontal in desktop Popover: {field_box} vs {op_box}"
    )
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
    cancel_btn.click()
    expect(editor_dialog).to_be_hidden()
    expect(status_chip).to_be_focused()

    # Click Title string chip -> styled Value TextInput (~32px with border), Enter commits and closes!
    title_chip = stage.get_by_role("button", name="Title: contains dashboard", exact=True)
    title_chip.click()
    expect(editor_dialog).to_be_visible()
    val_input = editor_dialog.locator("input[aria-label='Value']")
    expect(val_input).to_be_visible()
    val_metrics = val_input.evaluate(
        """el => {
            let box = el.parentElement;
            while (box && !box.querySelector(':scope > .nsh-border')) box = box.parentElement;
            return {
                boxH: box ? box.getBoundingClientRect().height : el.getBoundingClientRect().height,
                hasBorder: Boolean(box && box.querySelector(':scope > .nsh-border')),
                fontSize: parseFloat(getComputedStyle(el).fontSize),
            };
        }"""
    )
    assert val_metrics["boxH"] >= 28 and val_metrics["hasBorder"], (
        f"PowerSearch Value input must use styled TextInput, got {val_metrics}"
    )
    val_input.fill("analytics")
    page.keyboard.press("Enter")
    expect(editor_dialog).to_be_hidden()
    expect(stage.get_by_role("button", name="Title: contains analytics", exact=True)).to_be_visible()

    # Removing a chip or clicking Clear all must NOT auto-open suggestion listbox (#130).
    stage.get_by_role("button", name="Remove Status: is Open").click()
    page.wait_for_timeout(150)
    assert stage.get_by_role("listbox").count() == 0, (
        "Removing a PowerSearch chip must not auto-open suggestions"
    )
    stage.get_by_role("button", name="Clear all").click()
    page.wait_for_timeout(150)
    assert stage.get_by_role("listbox").count() == 0, (
        "Clicking Clear all in PowerSearch must not auto-open suggestions"
    )

    # 9A) Playground suite part 1:
    # - Focusable disabled Tab sequence (incl. unfocusedLayer Tokenizer, NO leaked Remove Tab stops on disabled Tokenizer)
    # - MultiSelector hasSearch=false Space/Enter toggling while staying open
    # - InputGroup height=36px & joined corners for Selector + MultiSelector + TextInput
    # - Selector/MultiSelector status icon replacing chevron & Clear left of status icon
    # - ComplexSelector width=280 aligning attached FieldStatus to 280px while description >300px
    run_playground(
        page,
        '''import { mount, signal, View, Text } from "nsh";
import {
  ComplexSelector,
  InputGroup,
  MultiSelector,
  Selector,
  TextInput,
  Token,
  Tokenizer,
  Typeahead,
} from "astryx-nsh";

const src = { bootstrap: () => [], search: () => [] };

function App() {
  const plainVals = signal<string[]>([]);
  return (
    <View class="p-3 gap-2 w-[480px]">
      <Token label="First" onClick={() => {}} />
      <Token label="Locked Chip" isDisabled onClick={() => {}} onRemove={() => {}} />
      <MultiSelector label="Locked Multi" options={["A"]} value={[]} isDisabled disabledMessage="Admin only" />
      <ComplexSelector label="Locked Complex" value="x" isDisabled disabledMessage="Policy">{() => <View />}</ComplexSelector>
      <Typeahead label="Locked Typeahead" searchSource={src} value={{ id: "1", label: "FrozenVal" }} isDisabled disabledMessage="Frozen" />
      <Tokenizer label="Locked Tokenizer" searchSource={src} value={[{ id: "a", label: "Alpha" }, { id: "b", label: "Beta" }]} isDisabled disabledMessage="Frozen" />
      <Tokenizer label="Locked Layer Tokenizer" tokenOverflowBehavior="unfocusedLayer" searchSource={src} value={[{ id: "a", label: "Alpha" }]} isDisabled disabledMessage="Frozen Layer" />

      <MultiSelector
        label="PlainMulti"
        options={[{ value: "a", label: "Alpha" }, { value: "b", label: "Beta" }]}
        value={plainVals()}
        onChange={(v) => plainVals.set(v)}
      />

      <InputGroup label="MyGroup" size="lg">
        <Selector label="GrpSel" width={140} options={["One", "Two"]} value="One" />
        <MultiSelector label="GrpMulti" options={["A", "B"]} value={[]} />
        <TextInput label="GrpText" value="" />
      </InputGroup>

      <Selector label="ErrInputSel" hasClear status={{ type: "error", message: "Bad input" }} options={[{ value: "one", label: "One" }]} value="one" />
      <Selector label="ErrSecSel" variant="secondary" status={{ type: "error", message: "Bad sec" }} options={[{ value: "one", label: "One" }]} value="one" />

      <ComplexSelector
        label="ErrCS"
        width={280}
        description="Choose a fruit and ripeness in one control. Arrow keys move across the grid."
        status={{ type: "error", message: "Bad blend" }}
        value="x"
        triggerLabel="Blend"
      >
        {() => <Text>Body</Text>}
      </ComplexSelector>
    </View>
  );
}
mount(App);''',
    )

    # 9a) Disabled Tab sequence: NO ghost input on valued disabled Typeahead, NO leaked Remove stops on disabled Tokenizer,
    # and unfocusedLayer disabled Tokenizer stays reachable!
    first_tok = stage.get_by_role("button", name="First", exact=True)
    expect(first_tok).to_be_visible()
    first_tok.focus()
    expected_labels = [
        "Locked Chip",
        "Remove Locked Chip",
        "Locked Multi",
        "Locked Complex",
        "FrozenVal",
        "Locked Tokenizer",
        "Locked Layer Tokenizer",
    ]
    for want in expected_labels:
        page.keyboard.press("Tab")
        got = page.evaluate("() => document.activeElement?.getAttribute('aria-label') || ''")
        assert got == want, f"Expected Tab focus on {want!r}, got {got!r}"

    # 9b) MultiSelector hasSearch=false keyboard Space & Enter toggle options while staying open (W3B-P0-1)
    plain_multi = stage.get_by_role("combobox", name="PlainMulti")
    plain_multi.focus()
    page.keyboard.press("Space")
    expect(stage.get_by_role("option", name="Alpha")).to_be_visible()
    page.keyboard.press("ArrowDown")
    page.keyboard.press("Space")
    page.wait_for_timeout(80)
    expect(stage.get_by_role("listbox")).to_be_visible()
    assert "1 selected" in (plain_multi.text_content() or ""), (
        f"Space must toggle option in hasSearch=false MultiSelector, got {plain_multi.text_content()!r}"
    )
    page.keyboard.press("ArrowDown")
    page.keyboard.press("Enter")
    page.wait_for_timeout(80)
    expect(stage.get_by_role("listbox")).to_be_visible()
    assert "2 selected" in (plain_multi.text_content() or ""), (
        f"Enter must toggle option in hasSearch=false MultiSelector, got {plain_multi.text_content()!r}"
    )
    page.keyboard.press("Escape")
    expect(stage.get_by_role("listbox")).to_be_hidden()

    # 9c) InputGroup height=36px & joined corners (F3)
    grp_metrics = page.evaluate(
        """() => {
            const selBox = document.querySelector('[role="combobox"][aria-label="GrpSel"]').parentElement;
            const msBox = document.querySelector('[role="combobox"][aria-label="GrpMulti"]').parentElement;
            const scs = getComputedStyle(selBox);
            const mcs = getComputedStyle(msBox);
            return {
                selH: selBox.getBoundingClientRect().height,
                selTL: scs.borderTopLeftRadius,
                selTR: scs.borderTopRightRadius,
                msH: msBox.getBoundingClientRect().height,
                msTL: mcs.borderTopLeftRadius,
                msTR: mcs.borderTopRightRadius,
            };
        }"""
    )
    assert abs(grp_metrics["selH"] - 36) <= 1, grp_metrics
    assert grp_metrics["selTL"] == "10px" and grp_metrics["selTR"] == "0px", grp_metrics
    assert abs(grp_metrics["msH"] - 36) <= 1, grp_metrics
    assert grp_metrics["msTL"] == "0px" and grp_metrics["msTR"] == "0px", grp_metrics

    # 9d) Status icon replaces chevron & Clear sits left of status icon; secondary has NO inline error icon (F4 / W3B-P1-3)
    err_info = page.evaluate(
        """() => {
            const inBox = document.querySelector('[role="combobox"][aria-label="ErrInputSel"]').parentElement;
            const secBox = document.querySelector('[role="combobox"][aria-label="ErrSecSel"]').parentElement;
            const clearBtn = inBox.querySelector('[role="button"][aria-label*="Clear"]');
            const inImgs = Array.from(inBox.querySelectorAll('img')).map(i => ({
                src: i.getAttribute('src') || '',
                x: i.getBoundingClientRect().x,
                w: i.getBoundingClientRect().width,
            }));
            const secImgs = Array.from(secBox.querySelectorAll('img')).map(i => i.getAttribute('src') || '');
            return {
                clearX: clearBtn ? clearBtn.getBoundingClientRect().x : null,
                inImgs,
                secImgs,
            };
        }"""
    )
    err_icon = [i for i in err_info["inImgs"] if "x-circle" in i["src"]]
    chev_in_err = [i for i in err_info["inImgs"] if "chevron" in i["src"]]
    assert len(err_icon) == 1 and len(chev_in_err) == 0, err_info
    assert err_info["clearX"] is not None and err_info["clearX"] < err_icon[0]["x"], err_info
    assert abs(err_icon[0]["w"] - 16) <= 1, err_info
    assert not any("x-circle" in s for s in err_info["secImgs"]) and any("chevron" in s for s in err_info["secImgs"]), err_info

    # 9e) ComplexSelector width=280 aligns attached FieldStatus to 280px while description >300px (F6)
    cs_err_metrics = page.evaluate(
        """() => {
            const box = document.querySelector('[role="combobox"][aria-label="ErrCS"]').parentElement;
            const bad = Array.from(document.querySelectorAll('span')).find(s => s.textContent === 'Bad blend');
            let statusBox = bad ? bad.parentElement : null;
            while (statusBox && statusBox.getBoundingClientRect().height < 24) statusBox = statusBox.parentElement;
            const desc = Array.from(document.querySelectorAll('span')).find(s => (s.textContent || '').includes('Choose a fruit and ripeness'));
            return {
                triggerW: box.getBoundingClientRect().width,
                statusW: statusBox ? statusBox.getBoundingClientRect().width : null,
                descW: desc ? desc.getBoundingClientRect().width : null,
            };
        }"""
    )
    assert abs(cs_err_metrics["triggerW"] - 280) <= 4, cs_err_metrics
    assert cs_err_metrics["statusW"] is not None and abs(cs_err_metrics["statusW"] - 280) <= 6, cs_err_metrics
    assert cs_err_metrics["descW"] is not None and cs_err_metrics["descW"] > 300, cs_err_metrics

    # 9B) Playground suite part 2:
    # - Token w-fit inside VStack + full-pill click + no aria-label on non-interactive div
    # - PowerSearch isReadOnly opacity=1 & Read only (not Disabled)
    # - RTL InternationalizationProvider dir="rtl" layout reversal
    run_playground(
        page,
        '''import { mount, signal, View, Text } from "nsh";
import {
  InternationalizationProvider,
  PowerSearch,
  Selector,
  Token,
  Typeahead,
} from "astryx-nsh";

const src = { bootstrap: () => [], search: () => [] };
const psConfig = {
  name: "records",
  fields: [{ key: "status", label: "Status", operators: [{ key: "is", label: "is", value: { type: "string" } }] }],
};

function App() {
  const tokClicks = signal(0);
  return (
    <View class="p-3 gap-2 w-[360px]">
      <View class="w-[280px] gap-1">
        <Token size="sm" label="ClickTok" onClick={() => tokClicks.update((n) => n + 1)} />
        <Token label="StaticTok" />
        <Text>{() => `tokClicks=${tokClicks()}`}</Text>
      </View>

      <PowerSearch
        label="ROPower"
        config={psConfig}
        filters={[{ field: "status", operator: "is", value: { type: "string", value: "Open" } }]}
        isReadOnly
      />

      <InternationalizationProvider locale="ar" dir="rtl">
        <View class="gap-1 w-[320px]">
          <Selector label="RTLSel" hasClear options={[{ value: "one", label: "One" }]} value="one" />
          <Typeahead label="RTLTa" hasClear searchSource={src} value={{ id: "1", label: "Banana" }} />
          <Token label="RTLTag" onRemove={() => {}} />
        </View>
      </InternationalizationProvider>
    </View>
  );
}
mount(App);''',
    )

    # 9f) Token shrinks to fit in VStack, full-pill click (left 3px padding), no aria-label on static div (F7 / W3B-P1-4)
    click_tok_btn = stage.get_by_role("button", name="ClickTok", exact=True)
    expect(click_tok_btn).to_be_visible()
    tok_pill_info = click_tok_btn.evaluate(
        """btn => {
            const pill = btn.parentElement;
            const r = pill.getBoundingClientRect();
            const staticSpan = Array.from(document.querySelectorAll('span')).find(s => s.textContent === 'StaticTok');
            const staticWrap = staticSpan ? staticSpan.parentElement.parentElement : null;
            return {
                pillW: r.width,
                pillX: r.x,
                pillY: r.y,
                pillH: r.height,
                pillCursor: getComputedStyle(pill).cursor,
                staticAriaLabel: staticWrap ? staticWrap.getAttribute('aria-label') : null,
            };
        }"""
    )
    assert tok_pill_info["pillW"] < 140, f"Token in VStack must not stretch to 280px: {tok_pill_info}"
    assert tok_pill_info["pillCursor"] == "pointer", tok_pill_info
    assert tok_pill_info["staticAriaLabel"] is None, tok_pill_info
    page.mouse.click(tok_pill_info["pillX"] + 3, tok_pill_info["pillY"] + tok_pill_info["pillH"] / 2)
    expect(stage.get_by_text("tokClicks=1")).to_be_visible()

    # 9g) PowerSearch isReadOnly does NOT dim to 0.5 or announce Disabled (F5)
    ro_metrics = page.evaluate(
        """() => {
            const inp = document.querySelector('input[aria-label="ROPower"]');
            let frame = inp.parentElement;
            while (frame && !frame.querySelector(':scope > .nsh-border')) frame = frame.parentElement;
            return {
                opacity: getComputedStyle(frame).opacity,
                desc: inp.getAttribute('aria-description') || '',
            };
        }"""
    )
    assert ro_metrics["opacity"] == "1", ro_metrics
    assert "Read only" in ro_metrics["desc"] and "Disabled" not in ro_metrics["desc"], ro_metrics

    # 9h) RTL InternationalizationProvider dir="rtl" reverses inline rows (W3B-P1-5)
    rtl_metrics = page.evaluate(
        """() => {
            const selBox = document.querySelector('[role="combobox"][aria-label="RTLSel"]').parentElement;
            const selClear = selBox.querySelector('[role="button"][aria-label*="RTLSel"]');
            const selText = Array.from(selBox.querySelectorAll('span')).find(s => s.textContent === 'One');

            const taClear = document.querySelector('[role="button"][aria-label$="RTLTa"]');
            const taToken = document.querySelector('[role="button"][aria-label="Banana"]');

            const remTag = document.querySelector('[role="button"][aria-label="Remove RTLTag"]');
            const tagSpan = Array.from(document.querySelectorAll('span')).find(s => s.textContent === 'RTLTag');

            return {
                selClearX: selClear.getBoundingClientRect().x,
                selTextX: selText.getBoundingClientRect().x,
                taClearX: taClear.getBoundingClientRect().x,
                taTokenX: taToken.getBoundingClientRect().x,
                remTagX: remTag.getBoundingClientRect().x,
                tagSpanX: tagSpan.getBoundingClientRect().x,
            };
        }"""
    )
    assert rtl_metrics["selClearX"] < rtl_metrics["selTextX"], f"RTL Selector clear must be left of text: {rtl_metrics}"
    assert rtl_metrics["taClearX"] < rtl_metrics["taTokenX"], f"RTL Typeahead clear must be left of token: {rtl_metrics}"
    assert rtl_metrics["remTagX"] < rtl_metrics["tagSpanX"], f"RTL Token remove must be left of label: {rtl_metrics}"

    # 10) Stage 3/4 regressions (real Chromium):
    # - B1: MultiSelector chevron click focuses combobox; Tab dismisses overlay and adjacent TextInput receives Space
    # - B2: <MediaTheme mode="dark"> on light page does NOT leak white-on-white into MultiSelector/ComplexSelector/Typeahead portals
    # - B3: PowerSearch Edit Popover with nested Typeahead stays open across Escape #1 (close menu) + Escape #2 (exit editing)
    run_playground(
        page,
        '''import { mount, signal, View, Text } from "nsh";
import {
  ComplexSelector,
  MediaTheme,
  MultiSelector,
  PowerSearch,
  TextInput,
  Typeahead,
} from "astryx-nsh";

const taSource = {
  bootstrap: () => [{ id: "alice", label: "Alice" }, { id: "alex", label: "Alex" }],
  search: (q: string) =>
    [{ id: "alice", label: "Alice" }, { id: "alex", label: "Alex" }].filter((i) =>
      i.label.toLowerCase().includes(q.toLowerCase()),
    ),
};

const psConfig = {
  name: "records",
  fields: [
    {
      key: "author",
      label: "Author",
      defaultOperator: "is",
      operators: [
        {
          key: "is",
          label: "is",
          value: { type: "string", searchSource: taSource },
        },
      ],
    },
  ],
};

function App() {
  const tabMultiVals = signal<string[]>([]);
  const notes = signal("");
  const mediaMultiVals = signal<string[]>([]);
  const mediaTaVal = signal<{ id: string; label: string } | null>(null);
  const psFilters = signal([
    { field: "author", operator: "is", value: { type: "string", value: "Alice" } },
  ]);
  return (
    <View class="p-3 gap-2 w-[420px]">
      <MultiSelector
        label="TabMulti"
        options={[{ value: "a", label: "Alpha" }, { value: "b", label: "Beta" }]}
        value={tabMultiVals()}
        onChange={(v) => tabMultiVals.set(v)}
      />
      <TextInput label="NextNotes" value={notes()} onChange={(v) => notes.set(v)} />

      <MediaTheme mode="dark">
        <View class="p-2 gap-2 bg-black">
          <MultiSelector
            label="MediaMulti"
            options={[{ value: "a", label: "Alpha", description: <Text>MediaMultiDesc</Text> }]}
            value={mediaMultiVals()}
            onChange={(v) => mediaMultiVals.set(v)}
          />
          <ComplexSelector label="MediaComplex" value="x" triggerLabel="PickMedia">
            {() => <Text>MediaComplexBody</Text>}
          </ComplexSelector>
          <Typeahead
            label="MediaTa"
            hasEntriesOnFocus
            searchSource={taSource}
            value={mediaTaVal()}
            onChange={(v) => mediaTaVal.set(v)}
            renderItem={(item) => <Text>{`MediaTa:${item.label}`}</Text>}
          />
        </View>
      </MediaTheme>

      <PowerSearch
        label="NestedPS"
        config={psConfig}
        filters={psFilters()}
        onChange={(next) => psFilters.set(next)}
      />
    </View>
  );
}
mount(App);''',
    )

    # 10a) B1: Clicking MultiSelector trailing chevron focuses combobox, then Tab dismisses & TextInput gets Space
    tab_multi = stage.get_by_role("combobox", name="TabMulti")
    expect(tab_multi).to_be_visible()
    chev_pos = tab_multi.evaluate(
        """el => {
            const box = el.parentElement;
            const r = box.getBoundingClientRect();
            return { x: r.right - 10, y: r.y + r.height / 2 };
        }"""
    )
    page.mouse.click(chev_pos["x"], chev_pos["y"])
    expect(stage.get_by_role("option", name="Alpha")).to_be_visible()
    active_after_chev = page.evaluate("() => document.activeElement?.getAttribute('aria-label') || ''")
    assert active_after_chev == "TabMulti", f"Chevron click must focus TabMulti combobox, got {active_after_chev!r}"
    page.keyboard.press("Tab")
    expect(stage.get_by_role("listbox")).to_be_hidden()
    active_after_tab = page.evaluate("() => document.activeElement?.getAttribute('aria-label') || ''")
    assert active_after_tab == "NextNotes", f"Tab must move focus to NextNotes, got {active_after_tab!r}"
    page.keyboard.type("hi there")
    next_notes = stage.get_by_role("textbox", name="NextNotes")
    assert next_notes.input_value() == "hi there", f"Space must not be hijacked, got {next_notes.input_value()!r}"
    assert "selected" not in (tab_multi.text_content() or ""), tab_multi.text_content()

    # 10b) B2: <MediaTheme mode="dark"> portal text stays dark/readable on light page
    def assert_readable_dark_text(text_label: str) -> None:
        rgb = page.evaluate(
            """label => {
                const span = Array.from(document.querySelectorAll('span')).find(s => (s.textContent || '').trim() === label);
                return span ? getComputedStyle(span).color : null;
            }""",
            text_label,
        )
        assert rgb is not None, f"Could not find portal text {text_label!r}"
        nums = [int(n) for n in re.findall(r"\d+", rgb)[:3]]
        lum = (0.299 * nums[0] + 0.587 * nums[1] + 0.114 * nums[2]) / 255.0
        assert lum < 0.55, f"Portal text {text_label!r} leaked MediaTheme dark white text: {rgb}"

    stage.get_by_role("combobox", name="MediaMulti").click()
    expect(stage.get_by_text("MediaMultiDesc")).to_be_visible()
    assert_readable_dark_text("MediaMultiDesc")
    page.keyboard.press("Escape")
    expect(stage.get_by_text("MediaMultiDesc")).to_be_hidden()

    stage.get_by_role("combobox", name="MediaComplex").click()
    expect(stage.get_by_text("MediaComplexBody")).to_be_visible()
    assert_readable_dark_text("MediaComplexBody")
    page.keyboard.press("Escape")
    expect(stage.get_by_text("MediaComplexBody")).to_be_hidden()

    stage.get_by_role("combobox", name="MediaTa").click()
    expect(stage.get_by_text("MediaTa:Alice")).to_be_visible()
    assert_readable_dark_text("MediaTa:Alice")
    page.keyboard.press("Escape")
    expect(stage.get_by_text("MediaTa:Alice")).to_be_hidden()

    # 10c) B3: PowerSearch Edit Popover with nested Typeahead stays open across Escape x2
    stage.get_by_role("button", name="Author: is Alice", exact=True).click()
    expect(stage.get_by_role("dialog")).to_be_visible()
    stage.get_by_role("button", name="Alice", exact=True).click()
    expect(stage.get_by_role("option", name="Alice")).to_be_visible()
    page.keyboard.press("Escape")
    expect(stage.get_by_role("option", name="Alice")).to_be_hidden()
    expect(stage.get_by_role("dialog")).to_be_visible()
    page.keyboard.press("Escape")
    expect(stage.get_by_role("button", name="Alice", exact=True)).to_be_visible()
    expect(stage.get_by_role("dialog")).to_be_visible()
    page.keyboard.press("Escape")
    expect(stage.get_by_role("dialog")).to_be_hidden()

    browser.close()
print("PASSED: wave3b_selectors_search_parity browser checks")
