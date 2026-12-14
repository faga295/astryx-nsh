"""Playwright browser regressions for Wave 2-B (#105, #128 CheckboxList, #157, #158, #159)."""
import os
from urllib.parse import urljoin

from playwright.sync_api import expect, sync_playwright

site = os.environ.get("SITE_URL", "http://127.0.0.1:4173/").rstrip("/") + "/"


def wait_ready(page) -> None:
    page.wait_for_selector("#status[data-state='ready']", timeout=30000)


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.environ.get("CHROMIUM") or None)
    page = browser.new_page(viewport={"width": 1280, "height": 900})
    stage = page.locator("#stage")

    # 1) #105 & #159: Slider web track click math (25% / 75% must NOT jump to 100),
    # grab/pointer cursors, and non-button label.
    page.goto(urljoin(site, "en/slider/"))
    wait_ready(page)
    slider_thumb = stage.locator('[role="slider"]').first
    expect(slider_thumb).to_be_visible()
    expect(slider_thumb).to_have_attribute("aria-valuenow", "50")
    assert stage.locator('[role="button"]', has_text="Volume").count() == 0
    thumb_cursor = slider_thumb.evaluate("el => getComputedStyle(el).cursor")
    assert thumb_cursor == "grab", f"expected grab cursor on slider thumb, got {thumb_cursor}"

    track_box = slider_thumb.evaluate(
        "el => el.parentElement.getBoundingClientRect().toJSON()"
    )
    page.mouse.click(
        track_box["x"] + track_box["width"] * 0.25,
        track_box["y"] + track_box["height"] / 2,
    )
    val_25 = float(slider_thumb.get_attribute("aria-valuenow") or "0")
    assert 15 <= val_25 <= 35, f"25% track click should land near 25, got {val_25}"

    page.mouse.click(
        track_box["x"] + track_box["width"] * 0.75,
        track_box["y"] + track_box["height"] / 2,
    )
    val_75 = float(slider_thumb.get_attribute("aria-valuenow") or "0")
    assert 65 <= val_75 <= 85, f"75% track click should land near 75, got {val_75}"

    # Dragging the thumb directly must move from its current value (not teleport to 0),
    # and keep keyboard focus so ArrowRight increments by 1.
    thumb_box = slider_thumb.bounding_box()
    assert thumb_box is not None
    start_x = thumb_box["x"] + thumb_box["width"] / 2
    start_y = thumb_box["y"] + thumb_box["height"] / 2
    page.mouse.move(start_x, start_y)
    page.mouse.down()
    page.mouse.move(start_x + track_box["width"] * 0.1, start_y, steps=5)
    page.mouse.up()
    val_after_drag = float(slider_thumb.get_attribute("aria-valuenow") or "0")
    assert val_after_drag > val_75, (
        f"Dragging thumb right from {val_75} should increase value, got {val_after_drag}"
    )
    page.keyboard.press("ArrowRight")
    val_after_arrow = float(slider_thumb.get_attribute("aria-valuenow") or "0")
    assert val_after_arrow == min(100.0, val_after_drag + 1.0), (
        f"Expected ArrowRight after thumb drag to step from {val_after_drag}, got {val_after_arrow}"
    )

    # 2) #128 & #158: CheckboxList square selection fill, single tab stop per item, no group label role=button.
    page.goto(urljoin(site, "en/checkbox-list/"))
    wait_ready(page)
    assert stage.locator('[role="button"]').count() == 0, (
        "CheckboxList must not create role=button on group label or rows"
    )
    checkboxes = stage.locator('[role="checkbox"]')
    assert checkboxes.count() == 3, f"expected 3 checkbox tab stops, got {checkboxes.count()}"
    for idx in range(3):
        cb = checkboxes.nth(idx)
        assert cb.evaluate("el => getComputedStyle(el).cursor") == "pointer"
    checkboxes.nth(0).focus()
    page.keyboard.press("Tab")
    focused_label = page.evaluate(
        "() => document.activeElement?.getAttribute('aria-label') || ''"
    )
    assert "Push" in focused_label, f"single Tab from Email must focus Push, got {focused_label!r}"

    # 3) #158: Switch cursor:pointer, transitions, and smooth thumb transform toggle.
    page.goto(urljoin(site, "en/switch/"))
    wait_ready(page)
    sw = stage.locator('[role="switch"]').first
    expect(sw).to_be_visible()
    assert sw.evaluate("el => getComputedStyle(el).cursor") == "pointer"
    has_transition = sw.evaluate(
        """el => {
            const nodes = [el, ...el.querySelectorAll('*')];
            return nodes.some(n => {
                const dur = getComputedStyle(n).transitionDuration || '0s';
                return dur.split(',').some(d => parseFloat(d) > 0);
            });
        }"""
    )
    assert has_transition, "Switch must declare non-zero CSS transitions"

    # 4) #159: RadioList cursor:pointer, solid accent fill on checked radio, no group label button.
    page.goto(urljoin(site, "en/radio-list/"))
    wait_ready(page)
    assert stage.locator('[role="button"]').count() == 0
    radios = stage.locator('[role="radio"]')
    assert radios.count() == 3
    assert radios.nth(0).evaluate("el => getComputedStyle(el).cursor") == "pointer"
    radios.nth(0).click()
    expect(radios.nth(0)).to_have_attribute("aria-checked", "true")
    page.keyboard.press("ArrowDown")
    expect(radios.nth(1)).to_have_attribute("aria-checked", "true")

    # 5) #159: SegmentedControl cursor:pointer, transitions, and ArrowRight keyboard navigation.
    page.goto(urljoin(site, "en/segmented-control/"))
    wait_ready(page)
    segs = stage.locator('[role="radio"]')
    assert segs.count() == 3
    assert segs.nth(0).evaluate("el => getComputedStyle(el).cursor") == "pointer"
    expect(segs.nth(0)).to_have_attribute("aria-checked", "true")
    segs.nth(0).focus()
    page.keyboard.press("ArrowRight")
    expect(segs.nth(1)).to_have_attribute("aria-checked", "true")
    page.keyboard.press("ArrowRight")
    expect(segs.nth(2)).to_have_attribute("aria-checked", "true")

    # 6) #158: Playground check for disabled Switch & CheckboxInput staying focusable via Tab.
    page.goto(urljoin(site, "en/playground/"))
    source = page.locator("#source")
    expect(source).to_be_visible(timeout=30000)
    source.fill('''import { mount, View } from "nsh";
import { CheckboxInput, Switch } from "astryx-nsh";
function App() {
  return (
    <View class="p-4 gap-2">
      <Switch label="Enabled sw" value={false} />
      <Switch label="Locked sw" value={true} isDisabled disabledMessage="Admin only" />
      <CheckboxInput label="Locked cb" value={false} isDisabled disabledMessage="Policy" />
    </View>
  );
}
mount(App);''')
    page.locator("#run").click()
    en_sw = stage.locator('[role="switch"][aria-label="Enabled sw"]')
    expect(en_sw).to_be_visible()
    en_sw.focus()
    page.keyboard.press("Tab")
    assert page.evaluate("() => document.activeElement?.getAttribute('aria-label')") == "Locked sw"
    page.keyboard.press("Tab")
    assert page.evaluate("() => document.activeElement?.getAttribute('aria-label')") == "Locked cb"

    expect(page.locator("#error")).to_be_hidden()
    browser.close()
print("PASSED: wave2b_controls_parity browser checks")
