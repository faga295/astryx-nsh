"""Playwright browser regressions for Wave 3-A (#127, #163, #164, #103 Date/Time part)."""
import datetime
import os
import re
from urllib.parse import urljoin

from playwright.sync_api import expect, sync_playwright

site = os.environ.get("SITE_URL", "http://127.0.0.1:4173/").rstrip("/") + "/"


def wait_ready(page) -> None:
    page.wait_for_selector("#status[data-state='ready']", timeout=30000)


def is_neutral_accent_muted(bg: str, dark: bool = False) -> bool:
    match = re.fullmatch(
        r"rgba\((\d+),\s*(\d+),\s*(\d+),\s*([0-9.]+)\)",
        bg.strip(),
    )
    if not match:
        return False
    red, green, blue = int(match.group(1)), int(match.group(2)), int(match.group(3))
    alpha = float(match.group(4))
    if dark:
        return (red, green, blue) == (255, 255, 255) and 0.03 <= alpha <= 0.06
    return (red, green, blue) == (0, 0, 0) and 0.04 <= alpha <= 0.07


def set_mode(page, mode: str) -> None:
    page.evaluate(
        """(mode) => {
            document.documentElement.dataset.mode = mode;
            window.dispatchEvent(new Event('astryx-appearance-change'));
        }""",
        mode,
    )
    page.wait_for_timeout(140)


def check_no_dark_black_text(page, label: str) -> None:
    bad = page.evaluate(
        """() => {
            const stage = document.querySelector('#stage');
            const out = [];
            for (const el of stage.querySelectorAll('span,div,input,button')) {
                const r = el.getBoundingClientRect();
                if (r.width === 0 || r.height === 0) continue;
                const cs = getComputedStyle(el);
                const directText = Array.from(el.childNodes).some(
                    n => n.nodeType === 3 && n.textContent.trim().length > 0
                );
                const isInput = el.tagName === 'INPUT';
                if ((directText || isInput) && (cs.color === 'rgb(0, 0, 0)' || cs.color === 'rgb(17, 17, 17)')) {
                    let bgLight = false;
                    let cur = el;
                    while (cur && cur !== stage) {
                        const m = getComputedStyle(cur).backgroundColor.match(/rgba?\\((\\d+),\\s*(\\d+),\\s*(\\d+)(?:,\\s*([\\d.]+))?\\)/);
                        if (m && (m[4] === undefined || parseFloat(m[4]) > 0.5)) {
                            const lum = 0.2126 * (+m[1]) + 0.7152 * (+m[2]) + 0.0722 * (+m[3]);
                            if (lum > 140) bgLight = true;
                            break;
                        }
                        cur = cur.parentElement;
                    }
                    if (!bgLight) {
                        out.push((isInput ? (el.value || el.placeholder) : el.textContent.trim()).slice(0, 32));
                    }
                }
            }
            return out;
        }"""
    )
    assert not bad, f"[{label}] found black text in dark mode: {bad}"


def find_bordered_wrapper(locator):
    return locator.evaluate(
        """el => {
            let cur = el.parentElement;
            while (cur && cur.id !== 'stage') {
                const borderEl = cur.querySelector(':scope > .nsh-border');
                if (borderEl) {
                    const cs = getComputedStyle(cur);
                    const bcs = getComputedStyle(borderEl);
                    return {
                        borderRadius: cs.borderRadius,
                        borderColor: bcs.borderTopColor,
                        borderWidth: bcs.borderTopWidth,
                        backgroundColor: cs.backgroundColor,
                        opacity: cs.opacity,
                        transitionDuration: cs.transitionDuration,
                        boxShadow: cs.boxShadow,
                        width: cur.getBoundingClientRect().width,
                        height: cur.getBoundingClientRect().height,
                    };
                }
                cur = cur.parentElement;
            }
            return null;
        }"""
    )


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.environ.get("CHROMIUM") or None)
    page = browser.new_page(viewport={"width": 1280, "height": 900})
    stage = page.locator("#stage")

    # =========================================================================
    # 1) Calendar (#127, #164)
    # =========================================================================
    page.goto(urljoin(site, "en/calendar/"))
    wait_ready(page)
    cal_group = stage.locator('[role="group"][aria-label="Calendar"]').first
    expect(cal_group).to_be_visible()

    cal_bg = cal_group.evaluate("el => getComputedStyle(el).backgroundColor")
    assert cal_bg in ("rgba(0, 0, 0, 0)", "transparent"), (
        f"Calendar root must be transparent (no outer card), got {cal_bg}"
    )

    # 3-letter English weekdays inside APG grid/columnheader
    col_headers = stage.locator('[role="grid"] [role="columnheader"]').all_text_contents()
    assert [h.strip() for h in col_headers] == ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"], (
        f"Expected 3-letter weekday headers Sun..Sat, got {col_headers}"
    )

    # 28x28 circular day button with border-radius: 9999px and cursor: pointer
    day15 = stage.locator('[role="button"][aria-label^="April 15, 2026"]').first
    day15_style = day15.evaluate(
        """el => {
            const cs = getComputedStyle(el);
            const r = el.getBoundingClientRect();
            return { w: r.width, h: r.height, radius: cs.borderRadius, cursor: cs.cursor, dur: cs.transitionDuration };
        }"""
    )
    assert abs(day15_style["w"] - 28.0) < 1.0 and abs(day15_style["h"] - 28.0) < 1.0, (
        f"Expected 28x28 day button, got {day15_style}"
    )
    assert "9999px" in day15_style["radius"], f"Expected circular 9999px radius, got {day15_style}"
    assert day15_style["cursor"] == "pointer", f"Expected pointer cursor on day, got {day15_style}"

    # Roving tabindex: exactly ONE day button inside [role="grid"] has tabIndex === 0
    tabbable_days = stage.locator('[role="grid"] [role="button"]').evaluate_all(
        "els => els.filter(el => el.tabIndex === 0).map(el => el.getAttribute('aria-label'))"
    )
    assert len(tabbable_days) == 1, f"Expected 1 roving tab stop in Calendar grid, got {tabbable_days}"

    # Outside-month day (March 31, 2026) is aria-disabled, cursor:default, opacity:0.5, non-clickable
    outside_day = stage.locator('[role="button"][aria-label="March 31, 2026"]').first
    outside_info = outside_day.evaluate(
        """el => {
            const cs = getComputedStyle(el);
            return {
                disabled: el.getAttribute('aria-disabled'),
                cursor: cs.cursor,
                opacity: parseFloat(cs.opacity),
            };
        }"""
    )
    assert outside_info["disabled"] == "true", f"Outside day must be aria-disabled: {outside_info}"
    assert outside_info["cursor"] == "default", f"Outside day cursor must be default: {outside_info}"
    assert abs(outside_info["opacity"] - 0.5) < 0.05, f"Outside day opacity should be 0.5: {outside_info}"
    outside_day.click(force=True)
    day15_cell = stage.locator('[role="cell"]:has([role="button"][aria-label^="April 15, 2026"])').first
    expect(day15_cell).to_have_attribute("aria-selected", "true")
    assert day15.get_attribute("aria-selected") is None, "role=button must not carry invalid aria-selected"

    # ArrowRight moves roving focus to April 16 and Enter selects it
    day15.focus()
    page.keyboard.press("ArrowRight")
    page.wait_for_timeout(80)
    focused_label = page.evaluate("() => document.activeElement?.getAttribute('aria-label')")
    assert focused_label == "April 16, 2026", f"Expected ArrowRight to focus April 16, got {focused_label!r}"
    page.keyboard.press("Enter")
    day16_cell = stage.locator('[role="cell"]:has([role="button"][aria-label^="April 16, 2026"])').first
    expect(day16_cell).to_have_attribute("aria-selected", "true")

    set_mode(page, "dark")
    check_no_dark_black_text(page, "calendar-dark")
    set_mode(page, "light")

    # =========================================================================
    # 2) DateInput (#127, #163, #103)
    # =========================================================================
    page.goto(urljoin(site, "en/date-input/"))
    wait_ready(page)
    date_input = stage.locator("input").first
    expect(date_input).to_be_visible()

    di_wrapper = find_bordered_wrapper(date_input)
    assert di_wrapper is not None
    assert di_wrapper["borderRadius"] == "10px", f"DateInput radius expected 10px, got {di_wrapper}"
    assert di_wrapper["borderColor"] == "rgb(212, 212, 212)", (
        f"DateInput light border expected rgb(212, 212, 212), got {di_wrapper}"
    )
    di_font = date_input.evaluate("el => getComputedStyle(el).fontSize")
    assert di_font == "14px", f"DateInput font-size expected 14px, got {di_font}"

    # Leading calendar icon is to the LEFT of the <input> and has cursor:pointer
    cal_toggle = stage.locator('[role="button"][aria-label="Open calendar"]').first
    assert cal_toggle.evaluate("el => getComputedStyle(el).cursor") == "pointer"
    toggle_box = cal_toggle.bounding_box()
    input_box = date_input.bounding_box()
    assert toggle_box and input_box and toggle_box["x"] < input_box["x"], (
        f"Expected leading calendar button before input: toggle={toggle_box}, input={input_box}"
    )

    # B4: Typing partial draft '2026-04-' + ArrowDown keeps focus on input, shows labeled dialog, no false blur error
    date_input.fill("2026-04-")
    date_input.press("ArrowDown")
    di_dialog = stage.locator('[role="dialog"][aria-label="Choose date"]').first
    expect(di_dialog).to_be_visible()
    assert page.evaluate("() => document.activeElement?.tagName") == "INPUT", (
        "ArrowDown on DateInput must keep focus inside <input>"
    )
    assert stage.get_by_text("Enter a valid date").count() == 0, (
        "ArrowDown on partial DateInput draft must not trigger false blur error"
    )
    page.keyboard.press("Escape")
    expect(di_dialog).to_be_hidden()
    date_input.fill("")

    # Open calendar popover, select a date, verify focus returns to input & clear button appears with cursor:pointer
    cal_toggle.click()
    expect(stage.locator('[role="grid"]').first).to_be_visible()
    stage.locator('[role="grid"] [role="button"]:not([aria-disabled="true"])').nth(10).click()
    page.wait_for_timeout(80)
    assert page.evaluate("() => document.activeElement?.tagName") == "INPUT", (
        "Selecting a date from DateInput calendar must restore focus to <input> (not BODY)"
    )
    clear_btn = stage.locator('[role="button"][aria-label="Clear Start date"]').first
    expect(clear_btn).to_be_visible()
    assert clear_btn.evaluate("el => getComputedStyle(el).cursor") == "pointer"
    clear_btn.click()
    expect(clear_btn).to_be_hidden()

    set_mode(page, "dark")
    check_no_dark_black_text(page, "date-input-dark")
    set_mode(page, "light")

    # =========================================================================
    # 3) DateRangeInput (#127, #163, #103)
    # =========================================================================
    page.goto(urljoin(site, "en/date-range-input/"))
    wait_ready(page)
    dr_trigger = stage.locator('[role="button"][aria-label^="Date range:"]').first
    expect(dr_trigger).to_be_visible()
    assert dr_trigger.evaluate("el => getComputedStyle(el).cursor") == "pointer"
    dr_wrapper = find_bordered_wrapper(dr_trigger)
    assert dr_wrapper is not None
    assert dr_wrapper["borderRadius"] == "10px", f"DateRangeInput radius expected 10px, got {dr_wrapper}"
    assert dr_wrapper["borderColor"] == "rgb(212, 212, 212)", (
        f"DateRangeInput light border expected rgb(212, 212, 212), got {dr_wrapper}"
    )

    # Leading calendar icon sits before the trigger text and uses secondary color (#6a6a6a)
    dr_icon = dr_trigger.locator("img, svg, canvas").first
    dr_icon_x = dr_icon.bounding_box()["x"]
    dr_icon_src = dr_icon.get_attribute("src") or ""
    assert "%236a6a6a" in dr_icon_src.lower() or "#6a6a6a" in dr_icon_src.lower(), (
        f"Expected secondary calendar icon stroke #6a6a6a, got {dr_icon_src[:120]}"
    )
    dr_text_x = dr_trigger.evaluate(
        """el => {
            const walker = document.createTreeWalker(el, NodeFilter.SHOW_TEXT);
            let node;
            while ((node = walker.nextNode())) {
                if (node.textContent.trim()) {
                    const range = document.createRange();
                    range.selectNodeContents(node);
                    return range.getBoundingClientRect().x;
                }
            }
            return -1;
        }"""
    )
    assert dr_icon_x < dr_text_x, f"Expected leading calendar icon ({dr_icon_x}) before text ({dr_text_x})"

    # Dynamic relative presets (Last 7 days) + Neutral active preset fill (NOT blue)
    dr_trigger.click()
    preset7 = stage.locator('[role="button"][aria-label="Last 7 days"]').first
    expect(preset7).to_be_visible()
    assert preset7.evaluate("el => getComputedStyle(el).cursor") == "pointer"
    preset7.click()
    today_year = str(datetime.date.today().year)
    trigger_text = dr_trigger.text_content() or ""
    assert "2026" not in trigger_text or today_year == "2026", (
        f"Expected dynamic relative preset, got {trigger_text!r}"
    )
    # Reopen and verify active preset has neutral accent-muted highlight (#0000000e), not blue,
    # and carries aria-current="true" without invalid aria-selected on role="button"
    dr_trigger.click()
    active_preset = stage.locator('[role="button"][aria-label="Last 7 days"]').first
    expect(active_preset).to_have_attribute("aria-current", "true")
    assert active_preset.get_attribute("aria-selected") is None
    active_bg = active_preset.evaluate("el => getComputedStyle(el).backgroundColor")
    assert is_neutral_accent_muted(active_bg), f"Expected Neutral accent-muted preset bg (#0000000e), got {active_bg}"
    page.keyboard.press("Escape")

    set_mode(page, "dark")
    check_no_dark_black_text(page, "date-range-input-dark")
    set_mode(page, "light")

    # =========================================================================
    # 4) DateTimeInput (#127, #163, #103)
    # =========================================================================
    page.goto(urljoin(site, "en/date-time-input/"))
    wait_ready(page)
    dt_inputs = stage.locator("input")
    assert dt_inputs.count() == 2
    dt_date = dt_inputs.nth(0)
    dt_time = dt_inputs.nth(1)

    date_wrap = find_bordered_wrapper(dt_date)
    time_wrap = find_bordered_wrapper(dt_time)
    assert date_wrap and time_wrap
    assert date_wrap["borderRadius"] == "10px" and time_wrap["borderRadius"] == "10px", (
        f"DateTimeInput expected 10px radii: date={date_wrap}, time={time_wrap}"
    )
    assert date_wrap["borderColor"] == "rgb(212, 212, 212)" and time_wrap["borderColor"] == "rgb(212, 212, 212)"
    assert abs(date_wrap["width"] - time_wrap["width"]) < 2.0, (
        f"Expected symmetric date/time segment widths (196px basis): date={date_wrap['width']}, time={time_wrap['width']}"
    )
    assert dt_date.evaluate("el => getComputedStyle(el).fontSize") == "14px"
    assert dt_time.evaluate("el => getComputedStyle(el).fontSize") == "14px"

    # Leading calendar icon on date segment
    dt_cal_btn = stage.locator('[role="button"][aria-label="Open calendar"]').first
    assert dt_cal_btn.evaluate("el => getComputedStyle(el).cursor") == "pointer"
    assert dt_cal_btn.bounding_box()["x"] < dt_date.bounding_box()["x"]

    # Focus styling updates border + inset box-shadow on both date and time boxes
    dt_date.focus()
    page.wait_for_timeout(180)
    date_focus_wrap = find_bordered_wrapper(dt_date)
    assert date_focus_wrap["boxShadow"] != "none", (
        f"DateTimeInput date segment must show focus-within inset ring: {date_focus_wrap}"
    )
    dt_time.focus()
    page.wait_for_timeout(180)
    time_focus_wrap = find_bordered_wrapper(dt_time)
    assert time_focus_wrap["boxShadow"] != "none", (
        f"DateTimeInput time segment must show focus-within inset ring: {time_focus_wrap}"
    )

    set_mode(page, "dark")
    check_no_dark_black_text(page, "date-time-input-dark")
    set_mode(page, "light")

    # =========================================================================
    # 5) TimeInput (#163, #103)
    # =========================================================================
    page.goto(urljoin(site, "en/time-input/"))
    wait_ready(page)
    ti_input = stage.locator("input").first
    expect(ti_input).to_be_visible()
    ti_wrap = find_bordered_wrapper(ti_input)
    assert ti_wrap is not None
    assert ti_wrap["borderRadius"] == "10px", f"TimeInput radius expected 10px, got {ti_wrap}"
    assert ti_wrap["borderColor"] == "rgb(212, 212, 212)", f"TimeInput border expected #d4d4d4, got {ti_wrap}"
    assert ti_wrap["width"] >= 120.0, f"TimeInput width expected >= 120px, got {ti_wrap}"
    assert ti_input.evaluate("el => getComputedStyle(el).fontSize") == "14px"

    set_mode(page, "dark")
    ti_dark = find_bordered_wrapper(ti_input)
    assert ti_dark["borderColor"] == "rgb(82, 82, 82)", (
        f"TimeInput dark border expected rgb(82, 82, 82) (#525252), got {ti_dark}"
    )
    check_no_dark_black_text(page, "time-input-dark")
    set_mode(page, "light")

    # =========================================================================
    # 6a) Playground: DateTimeInput non-modal listbox, split errors, disabled opacity & InputGroup
    # =========================================================================
    page.goto(urljoin(site, "en/playground/"))
    source = page.locator("#source")
    expect(source).to_be_visible(timeout=30000)
    source.fill('''import { mount, signal, View } from "nsh";
import {
  DateInput,
  DateTimeInput,
  InputGroup,
  InputGroupText,
  TimeInput,
} from "astryx-nsh";
function App() {
  const dt = signal("2026-08-10T09:00");
  return (
    <View class="p-4 gap-3">
      <InputGroup label="Joined Row">
        <InputGroupText>From</InputGroupText>
        <DateInput label="Grouped Date" value="2026-04-10" />
        <TimeInput label="Grouped Time" value="09:00" />
      </InputGroup>
      <DateTimeInput
        label="Preset DT"
        hourFormat="24h"
        timeOptionInterval={15}
        value={dt()}
        onChange={(v) => dt.set(v ?? "")}
      />
      <DateInput label="Locked Date" value="2026-04-10" isDisabled />
      <TimeInput label="Locked Time" value="09:00" isDisabled />
    </View>
  );
}
mount(App);''')
    page.locator("#run").click()
    preset_btn = stage.locator('[role="button"][aria-label="Choose preset time"]').first
    expect(preset_btn).to_be_visible(timeout=20000)
    assert preset_btn.evaluate("el => getComputedStyle(el).cursor") == "pointer"

    # Disabled inputs keep surface bg + opacity: 0.5
    locked_date = stage.locator('input[aria-label="Locked Date"]').first
    locked_wrap = find_bordered_wrapper(locked_date)
    assert abs(float(locked_wrap["opacity"]) - 0.5) < 0.05, f"Disabled DateInput opacity expected 0.5: {locked_wrap}"
    assert locked_wrap["backgroundColor"] == "rgb(255, 255, 255)", (
        f"Disabled DateInput must keep surface bg, got {locked_wrap}"
    )

    # B9 + B1 (Stage 3): DateInput inside InputGroup gets 0px corners, -1px overlap, AND opens calendar BELOW the row
    grp_date_input = stage.locator('input[aria-label="Grouped Date"]').first
    grp_date_wrap = find_bordered_wrapper(grp_date_input)
    assert grp_date_wrap["borderRadius"] == "0px", (
        f"Middle DateInput in InputGroup expected 0px radius, got {grp_date_wrap}"
    )
    grp_overlap = stage.locator('[role="group"][aria-label="Joined Row"]').first.evaluate(
        """grp => {
            const kids = Array.from(grp.children);
            if (kids.length < 3) return null;
            const r0 = kids[0].getBoundingClientRect();
            const r1 = kids[1].getBoundingClientRect();
            const r2 = kids[2].getBoundingClientRect();
            return { gap01: r1.x - r0.right, gap12: r2.x - r1.right, y1: r1.y, bottom1: r1.bottom };
        }"""
    )
    assert grp_overlap is not None and grp_overlap["gap01"] < 0 and grp_overlap["gap12"] < 0, (
        f"Expected -1px border overlap across InputGroup children, got {grp_overlap}"
    )
    stage.locator('[role="group"][aria-label="Joined Row"] [role="button"][aria-label="Open calendar"]').first.click()
    grp_cal_dialog = stage.locator('[role="dialog"][aria-label="Choose date"]').first
    expect(grp_cal_dialog).to_be_visible()
    page.wait_for_timeout(240)
    grp_dialog_box = grp_cal_dialog.bounding_box()
    assert grp_dialog_box and grp_dialog_box["y"] >= grp_overlap["bottom1"] - 1.0, (
        f"Grouped DateInput calendar must open below input row (bottom={grp_overlap['bottom1']}), got {grp_dialog_box}"
    )
    page.keyboard.press("Escape")
    expect(grp_cal_dialog).to_be_hidden()

    # B3 (Stage 3): Non-modal listbox has NO role=button ancestor, scrolls active option into view, closes on Shift+Tab
    preset_btn.click()
    listbox = stage.locator('[role="listbox"]').first
    expect(listbox).to_be_visible()
    assert stage.locator('[role="dialog"]').count() == 0, "Time preset popover must not mount role=dialog"
    assert stage.locator('[aria-label="Close popover"]').count() == 0, (
        "Time preset popover must not render Close popover button"
    )
    has_button_ancestor = listbox.evaluate("el => Boolean(el.parentElement?.closest('[role=\"button\"]'))")
    assert not has_button_ancestor, "Time options listbox must not be wrapped inside a role=button overlay"
    active_after_open = page.evaluate("() => document.activeElement?.getAttribute('aria-label')")
    assert active_after_open == "Preset DT (Time)", (
        f"Focus must remain on Preset DT (Time) when listbox opens, got {active_after_open!r}"
    )
    page.wait_for_timeout(120)
    open_scroll_top = listbox.evaluate("el => el.scrollTop")
    assert open_scroll_top > 0, f"Opening listbox at 09:00 must scroll active option into view, got scrollTop={open_scroll_top}"
    opt_check = listbox.locator('[role="option"]').evaluate_all(
        """els => ({
            count: els.length,
            anyFocusable: els.some(e => e.tabIndex >= 0),
            allPointer: els.every(e => getComputedStyle(e).cursor === 'pointer'),
        })"""
    )
    assert opt_check["count"] > 0 and not opt_check["anyFocusable"] and opt_check["allPointer"], (
        f"DateTimeInput time presets failed listbox/option parity: {opt_check}"
    )
    page.keyboard.press("End")
    page.wait_for_timeout(120)
    end_scroll_top = listbox.evaluate("el => el.scrollTop")
    assert end_scroll_top > open_scroll_top, (
        f"Pressing End in listbox must scroll 23:45 into view: open={open_scroll_top}, end={end_scroll_top}"
    )
    page.keyboard.press("Shift+Tab")
    expect(listbox).to_be_hidden()

    # Reopen, ArrowDown (from 09:00 -> 09:15) + Enter commits 09:15
    preset_btn.click()
    expect(listbox).to_be_visible()
    page.keyboard.press("ArrowDown")
    page.keyboard.press("Enter")
    expect(stage.locator('input[aria-label="Preset DT (Time)"]').first).to_have_value("09:15")

    # Click option directly still works cleanly
    preset_btn.click()
    expect(listbox).to_be_visible()
    listbox.locator('[role="option"][aria-label="10:30"]').first.click()
    expect(stage.locator('input[aria-label="Preset DT (Time)"]').first).to_have_value("10:30")

    # B2 (Stage 3): From unfocused time input, click chevron -> type '11:45' -> click outside blur commits cleanly!
    dt_date_in = stage.locator('input[aria-label="Preset DT (Date)"]').first
    dt_time_in = stage.locator('input[aria-label="Preset DT (Time)"]').first
    dt_date_in.focus()
    preset_btn.click()
    expect(listbox).to_be_visible()
    dt_time_in.fill("11:45")
    dt_date_in.click()
    page.wait_for_timeout(100)
    expect(listbox).to_be_hidden()
    expect(dt_time_in).to_have_value("11:45")

    # B2 + B5: From unfocused time input, click chevron -> type invalid '99:99' -> blur reports time error (not date error)
    preset_btn.click()
    expect(listbox).to_be_visible()
    dt_time_in.fill("99:99")
    dt_date_in.click()
    expect(stage.get_by_text("Enter a valid time")).to_be_visible()
    assert stage.get_by_text("Enter a valid date").count() == 0
    assert dt_time_in.get_attribute("aria-invalid") == "true"
    assert dt_date_in.get_attribute("aria-invalid") != "true"
    expect(page.locator("#error")).to_be_hidden()

    # =========================================================================
    # 6b) Playground: Calendar reactive range/hover bands & RTL Calendar/DateRangeInput
    # =========================================================================
    source.fill('''import { mount, signal, View } from "nsh";
import {
  Calendar,
  DateRangeInput,
  InternationalizationProvider,
} from "astryx-nsh";
function App() {
  const rng = signal({ start: "2026-04-12", end: "2026-04-16" });
  const rtlRange = signal(null);
  return (
    <View class="p-4 flex-row gap-6 items-start">
      <Calendar
        mode="range"
        focusDate="2026-04-12"
        value={rng()}
        onChange={(v) => rng.set(v)}
      />
      <InternationalizationProvider locale="ar-SA" dir="rtl">
        <View class="gap-3">
          <Calendar mode="single" focusDate="2026-04-15" value="2026-04-15" />
          <DateRangeInput
            label="RTL Range"
            value={rtlRange()}
            onChange={(v) => rtlRange.set(v)}
            presets={[
              { label: "Preset A", getRange: () => ({ start: "2026-04-10", end: "2026-04-15" }) },
            ]}
          />
        </View>
      </InternationalizationProvider>
    </View>
  );
}
mount(App);''')
    page.locator("#run").click()
    first_grid = stage.locator('[role="grid"]').nth(0)
    expect(first_grid).to_be_visible(timeout=20000)

    # B4: Calendar range band uses Neutral accent-muted (#0000000e) and stays reactive during hover preview!
    range_band_bgs = first_grid.locator('[role="cell"]').evaluate_all(
        """cells => {
            const bgs = [];
            for (const c of cells) {
                for (const child of c.children) {
                    if (child.getAttribute('role') !== 'button') {
                        const bg = getComputedStyle(child).backgroundColor;
                        if (bg && bg !== 'rgba(0, 0, 0, 0)') bgs.push(bg);
                    }
                }
            }
            return bgs;
        }"""
    )
    assert len(range_band_bgs) >= 5, f"Expected continuous range band across 5 days, got {range_band_bgs}"
    assert all(is_neutral_accent_muted(bg) for bg in range_band_bgs), (
        f"Expected Neutral accent-muted range band (#0000000e), got {range_band_bgs}"
    )

    # Click April 13 (inside existing 12..16 range) -> single anchor pill must have left:2px right:2px (not protruding 0px)
    first_grid.locator('[role="button"][aria-label^="April 13, 2026"]').first.click()
    apr13_band = first_grid.locator(
        '[role="cell"]:has([role="button"][aria-label^="April 13, 2026"])'
    ).first.evaluate(
        """cell => {
            const band = Array.from(cell.children).find(ch => ch.getAttribute('role') !== 'button');
            if (!band) return null;
            const cs = getComputedStyle(band);
            return { left: cs.left, right: cs.right, radius: cs.borderRadius };
        }"""
    )
    assert apr13_band and apr13_band["left"] == "2px" and apr13_band["right"] == "2px", (
        f"Single-anchor range band on Apr 13 must update reactively to pill insets, got {apr13_band}"
    )

    # Hover April 14 -> April 15 -> April 16: middle April 14 preview band must flatten to right:0px borderRadius:0px
    first_grid.locator('[role="button"][aria-label^="April 14, 2026"]').first.hover()
    first_grid.locator('[role="button"][aria-label^="April 15, 2026"]').first.hover()
    first_grid.locator('[role="button"][aria-label^="April 16, 2026"]').first.hover()
    page.wait_for_timeout(60)
    apr14_preview = first_grid.locator(
        '[role="cell"]:has([role="button"][aria-label^="April 14, 2026"])'
    ).first.evaluate(
        """cell => {
            const band = Array.from(cell.children).find(ch => ch.getAttribute('role') !== 'button');
            if (!band) return null;
            const cs = getComputedStyle(band);
            return { left: cs.left, right: cs.right, radius: cs.borderRadius };
        }"""
    )
    assert apr14_preview and apr14_preview["right"] == "0px" and apr14_preview["radius"] == "0px", (
        f"Continuous hover preview middle cell (Apr 14) must flatten right edge reactively, got {apr14_preview}"
    )

    # B10: RTL Calendar mirrors prev/next chevron icons and DateRangeInput sidebar divider sits on the LEFT
    rtl_prev = stage.locator('[role="button"][aria-label="Previous month"]').nth(1)
    rtl_next = stage.locator('[role="button"][aria-label="Next month"]').nth(1)
    rtl_prev_src = (rtl_prev.locator("img").first.get_attribute("src") or "").lower()
    rtl_next_src = (rtl_next.locator("img").first.get_attribute("src") or "").lower()
    assert "9%2018" in rtl_prev_src or "9 18" in rtl_prev_src, (
        f"RTL Previous month must render mirrored chevronRight, got {rtl_prev_src[:140]}"
    )
    assert "15%2018" in rtl_next_src or "15 18" in rtl_next_src, (
        f"RTL Next month must render mirrored chevronLeft, got {rtl_next_src[:140]}"
    )

    stage.locator('[role="button"][aria-label^="RTL Range"]').first.click()
    rtl_sidebar = stage.locator('[role="group"][aria-label="Preset date ranges"]').first
    expect(rtl_sidebar).to_be_visible()
    rtl_divider = rtl_sidebar.evaluate(
        """el => {
            const b = el.querySelector(':scope > .nsh-border');
            const cs = getComputedStyle(b || el);
            return { left: cs.borderLeftWidth, right: cs.borderRightWidth };
        }"""
    )
    assert rtl_divider["left"] == "1px" and rtl_divider["right"] == "0px", (
        f"RTL DateRangeInput preset sidebar divider must sit on left edge, got {rtl_divider}"
    )

    expect(page.locator("#error")).to_be_hidden()
    browser.close()
print("PASSED: wave3a_date_time_parity browser checks")
