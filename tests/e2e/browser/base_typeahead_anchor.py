"""Check the mounted anchor and the actual result-list bounds after each change."""
import argparse
from pathlib import Path
from playwright.sync_api import TimeoutError, expect
from helpers.editor_sample import editor_sample
from helpers.installed_sample import installed_sample

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--browser", choices=["chromium", "webkit"], default="chromium")
parser.add_argument("--editor", action="store_true")
args = parser.parse_args()
fixture = Path(__file__).resolve().parents[1] / "fixtures/BaseTypeaheadAnchor.tsx"
sample = (editor_sample(fixture.read_text(), args.browser, "typeahead") if args.editor
          else installed_sample(fixture, browser_name=args.browser, package_modules=True))
with sample as page:
    field = page.get_by_role("combobox", name="Anchored field")
    external = page.get_by_test_id("external-anchor")
    results = page.get_by_role("listbox")
    def check_bounds(popup, anchor, width):
        stage = page.locator("#stage")
        args_for_bounds = [popup.element_handle(), anchor.element_handle(), stage.element_handle(), width]
        try:
            page.wait_for_function("""([list, anchor, stage, width]) => {
                const box = list.getBoundingClientRect(), target = anchor.getBoundingClientRect();
                const surface = stage.getBoundingClientRect();
                const fits = width === "intrinsic" ? box.width > target.width && box.width <= surface.width - 31
                        : Math.abs(box.width - (width ?? surface.width - 32)) <= 1;
                    return fits &&
                    Math.abs(box.y - target.bottom - 4) <= 1 &&
                    Math.abs(box.x - Math.max(surface.left + 16,
                        Math.min(target.left, surface.right - 16 - box.width))) <= 1;
            }""", arg=args_for_bounds, timeout=4000)
        except TimeoutError as error:
            raise AssertionError(f"Popup {popup.bounding_box()}, anchor {anchor.bounding_box()}, "
                                 f"surface {stage.bounding_box()}, expected width {width}") from error

    for query, width in [("open", 210), ("wider", 270), ("direct", 210),
                         ("fallback", 120), ("long", "intrinsic"), ("tiny", 210), ("larger", 320), ("cap", None)]:
        field.fill(query)
        expect(results.get_by_role("option", name="Alpha")).to_be_visible()
        anchor = field if query == "fallback" else external
        check_bounds(results, anchor, width)
        expect(field).to_be_focused()
        print(query, results.bounding_box(), flush=True)
        if query == "open":
            external.hover()
            check_bounds(results, external, 250)
            page.mouse.move(0, 0)
    field.press("Escape")
    expect(results).to_have_count(0)
    page.get_by_role("button", name="Show details").click()
    dialog = page.get_by_role("dialog", name="Anchor details")
    expect(dialog).to_be_visible()
    check_bounds(dialog, external, None)
    print("Custom list and dialog geometry passed.")
