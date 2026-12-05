"""Exercise the remaining 16 P2 examples through the published WASM playground."""
import os
from urllib.parse import urljoin

from playwright.sync_api import expect, sync_playwright

site = os.environ.get("SITE_URL", "http://127.0.0.1:4173/").rstrip("/") + "/"

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.environ.get("CHROMIUM") or None)
    page = browser.new_page(viewport={"width": 1280, "height": 850})
    stage = page.locator("#stage")

    page.goto(urljoin(site, "en/alert-dialog/"))
    expect(stage.get_by_text("Status: Active")).to_be_visible(timeout=30000)
    stage.get_by_role("button", name="Delete project").click()
    expect(stage.get_by_text("Delete project?")).to_be_visible()
    stage.get_by_role("button", name="Delete", exact=True).click()
    expect(stage.get_by_text("Status: Project deleted")).to_be_visible()
    expect(stage.get_by_text("Delete project?")).to_be_hidden()

    page.goto(urljoin(site, "en/mobile-nav/"))
    expect(stage.get_by_text("Section: Overview")).to_be_visible(timeout=30000)
    stage.get_by_role("button", name="Open navigation").click()
    expect(stage.get_by_role("button", name="Deployments", exact=True)).to_be_visible()
    stage.get_by_role("button", name="Deployments", exact=True).click()
    expect(stage.get_by_text("Section: Deployments")).to_be_visible()

    page.goto(urljoin(site, "en/internationalization-provider/"))
    expect(stage.get_by_text("Locale: en-US (LTR)")).to_be_visible(timeout=30000)
    stage.get_by_role("button", name="zh-CN", exact=True).click()
    expect(stage.get_by_text("Locale: zh-CN (LTR)")).to_be_visible()
    expect(stage.get_by_text("欢迎，Astryx")).to_be_visible()
    stage.get_by_role("button", name="ar", exact=True).click()
    expect(stage.get_by_text("Locale: ar (RTL)")).to_be_visible()

    page.goto(urljoin(site, "en/layer/"))
    expect(stage.get_by_text("Layer: Closed · Toast: topEnd")).to_be_visible(timeout=30000)
    stage.get_by_role("button", name="Open layer").click()
    expect(stage.get_by_text("Anchored context layer")).to_be_visible()
    stage.get_by_role("button", name="Close", exact=True).click()
    expect(stage.get_by_text("Anchored context layer")).to_be_hidden()

    page.goto(urljoin(site, "en/media-theme/"))
    expect(stage.get_by_text("Overlay controls (dark mode)")).to_be_visible(timeout=30000)
    stage.get_by_role("button", name="Action (0)").click()
    expect(stage.get_by_role("button", name="Action (1)")).to_be_visible()
    stage.get_by_role("button", name="Off", exact=True).click()
    expect(stage.get_by_text("Overlay controls (off mode)")).to_be_visible()
    expect(stage.get_by_role("button", name="Action (1)")).to_be_visible()

    page.goto(urljoin(site, "en/syntax-theme/"))
    expect(stage.get_by_text("Theme: one-dark-pro")).to_be_visible(timeout=30000)
    stage.get_by_role("button", name="Dracula", exact=True).click()
    expect(stage.get_by_text("Theme: dracula")).to_be_visible()

    page.goto(urljoin(site, "en/nav-heading-menu/"))
    expect(stage.get_by_text("Workspace: Studio")).to_be_visible(timeout=30000)
    stage.get_by_role("button", name="Studio").click()
    stage.get_by_role("menuitem", name="Analytics").click()
    expect(stage.get_by_text("Workspace: Analytics")).to_be_visible()

    page.goto(urljoin(site, "en/checkbox-list/"))
    expect(stage.get_by_text("Selected: email")).to_be_visible(timeout=30000)
    stage.get_by_role("checkbox", name="Push").click()
    expect(stage.get_by_text("Selected: email, push")).to_be_visible()

    all_slugs = [
        "center",
        "field-status",
        "indicator",
        "input-group",
        "checkbox-list",
        "item",
        "context-menu",
        "chat-dictation-button",
        "nav-icon",
        "nav-heading-menu",
        "mobile-nav",
        "alert-dialog",
        "internationalization-provider",
        "layer",
        "media-theme",
        "syntax-theme",
    ]
    for slug in all_slugs:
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
    print("p2_remaining browser e2e passed (interactive + 16/16 pages zero alerts)")
