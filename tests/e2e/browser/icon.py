"""Verify standalone Neutral icons in the built documentation and TSX runtime."""
import os
from urllib.parse import urljoin

from playwright.sync_api import expect, sync_playwright

site = os.environ.get("SITE_URL", "http://127.0.0.1:4173/").rstrip("/") + "/"

with sync_playwright() as playwright:
    browser = playwright.chromium.launch(executable_path=os.environ.get("CHROMIUM") or None)
    page = browser.new_page(color_scheme="light")
    page.goto(urljoin(site, "en/icon/"))
    stage = page.locator("#stage")
    expect(stage.locator("img")).to_have_count(3, timeout=30000)
    expect(stage.get_by_role("img")).to_have_count(2)
    expect(stage.get_by_role("img", name="Schedule")).to_have_css("width", "20px")
    expect(stage.get_by_role("img", name="Saved")).to_have_css("width", "24px")

    def stroke_color(image):
        return image.evaluate("""async img => {
          await img.decode();
          const markup = await (await fetch(img.currentSrc)).text();
          const svg = new DOMParser().parseFromString(markup, 'image/svg+xml');
          const context = document.createElement('canvas').getContext('2d');
          context.strokeStyle = svg.documentElement.getAttribute('stroke');
          return context.strokeStyle;
        }""")

    assert stroke_color(stage.get_by_role("img", name="Saved").locator("img")) == "#2f7d33"
    page.goto(urljoin(site, "en/playground/?sample=Icon"))
    expect(stage.get_by_role("img", name="Schedule")).to_be_visible(timeout=30000)
    page.locator("#source").fill("""import { mount, signal, View } from "nsh";
import { Button, Icon } from "astryx-nsh";
function App() {
  const active = signal(false);
  return <View>
    <Icon icon={active() ? "check" : "clock"} size={active() ? "lg" : "xsm"} color={active() ? "success" : "warning"}
      label={active() ? "Complete" : "Pending"} />
    <Icon icon="unknownIcon" label="Unknown" />
    <Button label="Complete task" onClick={() => active.set(true)} />
  </View>;
}
mount(App);
""")
    page.locator("#run").click()
    expect(stage.get_by_role("img", name="Pending")).to_have_css("width", "12px")
    expect(stage.locator("img")).to_have_count(1)
    assert stroke_color(stage.locator("img")) == "#836700"
    first = stage.locator("img").evaluate("(img) => img.decode().then(() => img.currentSrc)")
    stage.get_by_role("button", name="Complete task").click()
    expect(stage.get_by_role("img", name="Complete", exact=True)).to_have_css("width", "24px")
    expect(stage.get_by_role("img", name="Pending")).to_have_count(0)
    last = stage.locator("img").evaluate("(img) => img.decode().then(() => img.currentSrc)")
    assert last != first
    assert stroke_color(stage.locator("img")) == "#2f7d33"
    page.goto(urljoin(site, "en/banner/"))
    show = stage.get_by_role("button", name="Show details for Scheduled maintenance")
    hide = stage.get_by_role("button", name="Hide details for Scheduled maintenance")
    dismiss = stage.get_by_role("button", name="Dismiss Scheduled maintenance")

    def centered_icon(control):
        image = control.locator("img")
        expect(image).to_be_visible()
        image.evaluate("(img) => img.decode()")
        button_box = control.bounding_box()
        icon_box = image.bounding_box()
        assert icon_box["width"] == icon_box["height"] == 16
        for axis, length in [("x", "width"), ("y", "height")]:
            offset = icon_box[axis] - button_box[axis]
            assert abs(offset - (button_box[length] - icon_box[length]) / 2) < 0.6

    centered_icon(show)
    centered_icon(dismiss)
    show.click()
    centered_icon(hide)
    hide.click()
    expect(show).to_be_visible()
    print("Icon sizing, reactive artwork, accessible names and decorative icons passed")
    browser.close()
