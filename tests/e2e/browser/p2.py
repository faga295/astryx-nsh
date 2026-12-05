"""Exercise the P2 examples through the published WASM playground."""
import os
from urllib.parse import urljoin

from playwright.sync_api import expect, sync_playwright

site = os.environ.get("SITE_URL", "http://127.0.0.1:4173/").rstrip("/") + "/"

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.environ.get("CHROMIUM") or None)
    page = browser.new_page(viewport={"width": 1280, "height": 850})
    stage = page.locator("#stage")

    page.goto(urljoin(site, "en/pagination/"))
    expect(stage.get_by_role("button", name="Next page")).to_be_visible(timeout=30000)
    prev_btn = stage.get_by_role("button", name="Previous page")
    expect(prev_btn).to_have_attribute("aria-disabled", "true")
    stage.get_by_role("button", name="Next page").click()
    expect(prev_btn).not_to_have_attribute("aria-disabled", "true")

    page.goto(urljoin(site, "en/stepper/"))
    expect(stage.get_by_text("Profile")).to_be_visible(timeout=30000)
    stage.get_by_role("button", name="Account").click()
    expect(stage.get_by_text("Account")).to_be_visible()

    page.goto(urljoin(site, "en/bottom-sheet/"))
    open_sheet = stage.get_by_role("button", name="Open bottom sheet")
    expect(open_sheet).to_be_visible(timeout=30000)
    open_sheet.click()
    expect(stage.get_by_text("Choose how to share this project.")).to_be_visible()
    stage.get_by_role("button", name="Done", exact=True).click()
    expect(stage.get_by_text("Choose how to share this project.")).to_be_hidden()

    page.goto(urljoin(site, "en/lightbox/"))
    open_lb = stage.get_by_role("button", name="Open lightbox")
    expect(open_lb).to_be_visible(timeout=30000)
    open_lb.click()
    expect(stage.get_by_text("Astryx icon preview")).to_be_visible()
    stage.get_by_role("button", name="Next item").click()
    expect(stage.get_by_text("Gallery navigation")).to_be_visible()
    stage.get_by_role("button", name="Close lightbox").click()
    expect(stage.get_by_text("Gallery navigation")).to_be_hidden()

    page.goto(urljoin(site, "en/complex-selector/"))
    combo = stage.get_by_role("combobox", name="Theme swatch")
    expect(combo).to_be_visible(timeout=30000)
    combo.click()
    stage.get_by_role("button", name="Success", exact=True).click()
    expect(combo).to_contain_text("Success")
    expect(stage.get_by_role("button", name="Success", exact=True)).to_be_hidden()

    page.goto(urljoin(site, "en/top-nav/"))
    expect(stage.get_by_text("Section: Overview")).to_be_visible(timeout=30000)
    stage.get_by_role("button", name="Components", exact=True).click()
    expect(stage.get_by_text("Section: Components")).to_be_visible()

    page.goto(urljoin(site, "en/calendar/"))
    expect(stage.get_by_text("Selected: 2026-03-15")).to_be_visible(timeout=30000)
    stage.get_by_role("button", name="March 20, 2026").click()
    expect(stage.get_by_text("Selected: 2026-03-20")).to_be_visible()

    page.goto(urljoin(site, "en/date-input/"))
    expect(stage.get_by_text("ISO value: 2026-04-12")).to_be_visible(timeout=30000)
    stage.get_by_role("button", name="Open calendar").click()
    stage.get_by_role("button", name="April 18, 2026").click()
    expect(stage.get_by_text("ISO value: 2026-04-18")).to_be_visible()
    expect(stage.get_by_role("button", name="April 18, 2026")).to_be_hidden()

    page.goto(urljoin(site, "en/date-range-input/"))
    expect(stage.get_by_text("Range: 2026-07-01 to 2026-07-07")).to_be_visible(timeout=30000)
    stage.get_by_role("button", name="Reporting period", expanded=False).click()
    stage.get_by_role("button", name="Mid July sprint").click()
    expect(stage.get_by_text("Range: 2026-07-08 to 2026-07-14")).to_be_visible()
    expect(stage.get_by_role("button", name="Mid July sprint")).to_be_hidden()

    page.goto(urljoin(site, "en/date-time-input/"))
    expect(stage.get_by_text("ISO datetime: 2026-08-10T09:00")).to_be_visible(timeout=30000)
    stage.get_by_role("button", name="Choose preset time").click()
    stage.get_by_role("button", name="10:30", exact=True).click()
    expect(stage.get_by_text("ISO datetime: 2026-08-10T10:30")).to_be_visible()
    expect(stage.get_by_role("button", name="10:30", exact=True)).to_be_hidden()

    page.goto(urljoin(site, "en/rich-text-view/"))
    expect(stage.get_by_text("Architecture Note")).to_be_visible(timeout=30000)

    page.goto(urljoin(site, "en/rich-text-editor-toolbar/"))
    expect(stage.get_by_text("Output: Format this line")).to_be_visible(timeout=30000)
    stage.get_by_role("button", name="Bold", exact=True).click()
    expect(stage.get_by_text("Output: **Format this line**")).to_be_visible()

    all_p2_slugs = [
        "aspect-ratio",
        "avatar-group",
        "blockquote",
        "timer",
        "pagination",
        "stepper",
        "slider",
        "carousel",
        "toggle-button-group",
        "bottom-sheet",
        "lightbox",
        "complex-selector",
        "top-nav",
        "top-nav-menu",
        "top-nav-mega-menu",
        "top-nav-mega-menu-featured-card",
        "calendar",
        "date-input",
        "date-range-input",
        "time-input",
        "date-time-input",
        "rich-text-view",
        "rich-text-editor",
        "rich-text-editor-toolbar",
        "rich-text-editor-auto-link-plugin",
    ]
    for slug in all_p2_slugs:
        errors = []
        on_err = lambda err, bag=errors: bag.append(str(err))
        page.on("pageerror", on_err)
        page.goto(urljoin(site, f"en/{slug}/"))
        page.wait_for_function(
            "() => (document.querySelector('#stage')?.children.length ?? 0) > 0 || "
            "(document.querySelector('main [role=alert]')?.textContent?.trim().length ?? 0) > 0",
            timeout=20000,
        )
        alerts = [
            text.strip()
            for text in page.locator("main [role=alert]").all_inner_texts()
            if text.strip()
        ]
        page.remove_listener("pageerror", on_err)
        assert not alerts and not errors, f"{slug} failed: alerts={alerts} errors={errors}"

    browser.close()
    print("p2 browser e2e passed (interactive + 25/25 pages zero alerts)")
