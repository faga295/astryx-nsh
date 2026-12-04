from contextlib import contextmanager
import os
from pathlib import Path
import subprocess
import tempfile
from urllib.parse import urljoin

from playwright.sync_api import sync_playwright


@contextmanager
def installed_sample(example, *, rtl=False, touch=False, browser_name="chromium", locale=None, package_modules=False):
    """Build an installed NSH example and mount it against the published WASM runtime."""
    repo = Path(__file__).resolve().parents[4]
    site = os.environ.get("SITE_URL", "http://127.0.0.1:4173/").rstrip("/") + "/"
    with tempfile.TemporaryDirectory() as bundle, sync_playwright() as pw:
        subprocess.run([repo / "scripts/nsh", "build", example, "-o", bundle],
                       cwd=repo, stdout=subprocess.DEVNULL, check=True)
        engine = getattr(pw, browser_name)
        executable = os.environ.get("CHROMIUM") if browser_name == "chromium" else None
        browser = engine.launch(executable_path=executable or None)
        try:
            page = browser.new_page(has_touch=touch, locale=locale)
            page.route(urljoin(site, "installed-test"), lambda route: route.fulfill(
                content_type="text/html", body='<div id="stage" style="width:600px;height:480px"></div>'))
            page.goto(urljoin(site, "installed-test"))
            if rtl:
                page.evaluate('document.documentElement.dir = "rtl"')
            page.evaluate("""async ({site, source}) => {
                const {createPlayer} = await import(site + "runtime/nsh.js");
                const player = await createPlayer(document.querySelector("#stage"), {wasm: site + "runtime/playground.wasm"});
                await player.runSource(source, {name: "bundle.js"});
            }""", {"site": site, "source": (Path(bundle) / "bundle.js").read_text()})
            yield page
        finally:
            browser.close()
