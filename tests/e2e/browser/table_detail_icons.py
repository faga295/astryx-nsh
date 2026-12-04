"""Check detail toggle artwork, geometry, direction, and focus through the installed package."""
import argparse

from playwright.sync_api import expect
from helpers.installed_sample import installed_sample


parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--browser", choices=["chromium", "webkit"], default="chromium")
parser.add_argument("--require-reusable-static-artwork", action="store_true",
                    help="also require both buttons to mount the same caller-owned static JSX node")
parser.add_argument("--require-static-resting-boxes", action="store_true",
                    help="also require unpositioned descendants in each collapsed disclosure")
args = parser.parse_args()

for rtl in [False, True]:
    with installed_sample("tests/e2e/fixtures/TableDetailIcons.tsx", rtl=rtl, browser_name=args.browser, locale="en-US") as page:
        button = lambda name: page.get_by_role("button", name=name, exact=True)
        toggle = button("Expand Design")
        expect(toggle.get_by_test_id("chevron-sm")).to_be_visible()
        expect(button("Expand Docs").get_by_test_id("chevron-sm")).to_be_visible()
        blank = button("Expand Archive")
        expect(blank).to_have_attribute("aria-expanded", "false")
        expect(blank.locator("svg, img, [data-testid]")).to_have_count(0)
        default = button("Expand Default")
        default_art = default.locator("img, svg")
        expect(default_art).to_have_count(1)
        # Native Shell re-tints SVGs on hover, giving identical paths distinct blob URLs.
        def paths(art):
            return art.evaluate("""async el => {
                const svg = el.tagName.toLowerCase() === 'svg' ? el :
                    new DOMParser().parseFromString(await (await fetch(el.currentSrc || el.src)).text(), 'image/svg+xml');
                return [...svg.querySelectorAll('path, polyline, line')].map(p =>
                    ['d', 'points', 'x1', 'x2', 'y1', 'y2'].map(k => p.getAttribute(k)).filter(v => v !== null).join(','));
            }""")
        if args.require_static_resting_boxes:
            positions = default.locator("*").evaluate_all(
                "nodes => nodes.map(n => getComputedStyle(n).position).filter(p => p !== 'static')")
            assert not positions, f"Collapsed toggle has positioned descendants: {positions}"
        default_paths = paths(default_art)
        assert default_paths and all(default_paths)
        height = lambda el: el.evaluate("e => e.closest('[role=row]').getBoundingClientRect().height")
        assert height(default) > 0
        for el in [toggle, blank]:
            assert height(el) == height(default)
            assert el.bounding_box()["width"] == el.bounding_box()["height"] == 24
        assert toggle.get_by_test_id("chevron-sm").bounding_box()["width"] == 16
        # Compare the actual composed CSS matrix (allow fractional values during transition).
        def expect_glyph_turn(control, expected):
            page.wait_for_function("""([glyph, expected]) => {
                const m = new DOMMatrix(getComputedStyle(glyph).transform.replace('none', ''));
                return [m.a,m.b,m.c,m.d].every((v,i) => Math.abs(v - expected[i]) < 0.001)
            }""", arg=[control.locator(":scope > *").first.element_handle(), expected])
        expect_glyph_turn(toggle, [-1 if rtl else 1, 0, 0, 1])
        toggle.focus()
        page.keyboard.press("Enter")
        opened = button("Collapse Design")
        expect(opened).to_be_focused()
        expect(opened).to_have_attribute("aria-expanded", "true")
        expect(page.get_by_text("Details of Design")).to_be_visible()
        art = opened.get_by_test_id("menu-lg-filled")
        expect(art).to_be_visible()
        expect_glyph_turn(opened, [0, 1, 1 if rtl else -1, 0])
        assert abs(art.bounding_box()["width"] - 24) < 0.1
        assert height(opened) == height(default)
        blank.click()
        expect(page.get_by_text("Details of Archive")).to_be_visible()
        expect(button("Collapse Archive")).to_have_attribute("aria-expanded", "true")
        button("Switch outer theme").click()
        expect(art).to_have_count(0)
        expect(opened).to_have_attribute("aria-expanded", "true")
        button("Switch outer theme").click()
        expect(art).to_be_visible()
        expect(button("Collapse Archive").locator("svg, img, [data-testid]")).to_have_count(0)
        default.click()
        default_open = button("Collapse Default")
        expect(default_open).to_have_attribute("aria-expanded", "true")
        expect_glyph_turn(default_open, [0, 1, 1 if rtl else -1, 0])
        assert paths(default_open.locator("img, svg")) == default_paths
        button("Use named icon").click()
        menu = opened.locator("img, svg")
        expect(menu).to_have_count(1)
        menu_paths = paths(menu)
        assert menu_paths and menu_paths != default_paths
        assert paths(button("Expand Docs").locator("img, svg")) == menu_paths
        if args.require_reusable_static_artwork:
            button("Use static artwork").click()
            for control in [opened, button("Expand Docs")]:
                expect(control.get_by_test_id("static-menu")).to_be_visible()
        print(f"{'RTL' if rtl else 'LTR'} scoped slot, fallback size, variant, null, rotation, keyboard and stable row height passed.")
