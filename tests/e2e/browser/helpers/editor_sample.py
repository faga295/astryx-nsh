from contextlib import contextmanager
import os
from urllib.parse import urljoin

from playwright.sync_api import expect, sync_playwright


@contextmanager
def editor_sample(source, browser_name, component):
    """Run TSX through a component page's editable source and Run button."""
    site = os.environ.get("SITE_URL", "http://127.0.0.1:4173/").rstrip("/") + "/"
    with sync_playwright() as pw:
        executable = os.environ.get("CHROMIUM") if browser_name == "chromium" else None
        browser = getattr(pw, browser_name).launch(executable_path=executable or None)
        try:
            page = browser.new_page(locale="en-US")
            page.goto(urljoin(site, f"en/{component}/"))
            ready = page.locator("#workbench").get_attribute("data-ready")
            expect(page.locator("#status")).to_have_text(ready, timeout=30000)
            page.locator("#source").fill(source)
            page.locator("#run").click()
            page.wait_for_function("!document.querySelector('#run').disabled")
            assert page.locator("#error").is_hidden(), page.locator("#error").text_content()
            yield page
        finally:
            browser.close()
