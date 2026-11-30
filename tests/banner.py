"""Exercise the Banner in the built documentation runtime with Chromium."""
import os
from urllib.parse import urljoin

from playwright.sync_api import expect, sync_playwright

site = os.environ.get("SITE_URL", "http://127.0.0.1:4173/").rstrip("/") + "/"
details = "Running tasks will pause and resume after maintenance."

with sync_playwright() as playwright:
    browser = playwright.chromium.launch(executable_path=os.environ.get("CHROMIUM") or None)
    page = browser.new_page(
        locale="en-US", color_scheme="light", viewport={"width": 1280, "height": 1024}
    )
    page.goto(urljoin(site, "en/banner/"))
    article = page.locator("#article")
    stage = page.locator("#stage")
    notice = stage.get_by_text("Scheduled maintenance", exact=True)
    expect(notice).to_be_visible(timeout=30000)
    expect(article).to_contain_text("BannerProps")
    expect(article).to_contain_text('banner("Scheduled maintenance", BannerStatus::Info)')
    expect(stage.get_by_text("Storage is almost full", exact=True)).to_be_visible()
    expect(stage.get_by_text("Check your network connection, then reconnect.")).to_be_visible()
    expect(stage.get_by_text("Preferences saved", exact=True)).to_be_visible()
    expect(stage.get_by_role("alert")).to_have_count(0)
    assert all(not content.strip() for content in stage.locator("[aria-live]").all_text_contents())

    colors = [
        ("Scheduled maintenance", "rgb(0, 57, 120)", "rgb(161, 202, 255)"),
        ("Storage is almost full", "rgb(75, 57, 0)", "rgb(238, 196, 72)"),
        ("Workspace connection failed", "rgb(118, 0, 12)", "rgb(255, 174, 167)"),
        ("Preferences saved", "rgb(0, 73, 11)", "rgb(144, 202, 144)"),
    ]
    for title, light, _ in colors:
        expect(stage.get_by_text(title, exact=True)).to_have_css("color", light)
    tools = page.locator("#tools")
    tools.get_by_role("button", name="Dark").click()
    for title, _, dark in colors:
        expect(stage.get_by_text(title, exact=True)).to_have_css("color", dark)
    tools.get_by_role("button", name="Light").click()
    print("All four status colors follow light and dark appearance")

    opener = stage.get_by_role("button", name="Hide maintenance notice")
    action = stage.get_by_role("button", name="Review schedule")
    show = stage.get_by_role("button", name="Show details for Scheduled maintenance")
    hide = stage.get_by_role("button", name="Hide details for Scheduled maintenance")
    dismiss = stage.get_by_role("button", name="Dismiss Scheduled maintenance")

    opener.focus()
    page.keyboard.press("Tab")
    expect(action).to_be_focused()
    page.keyboard.press("Enter")
    expect(stage.get_by_text("Schedule reviewed", exact=True)).to_be_visible()
    page.keyboard.press("Tab")
    expect(show).to_be_focused()
    expect(show).to_have_attribute("aria-expanded", "false")
    expect(stage.get_by_text(details)).to_have_count(0)
    page.keyboard.press("Space")
    expect(hide).to_be_focused()
    expect(hide).to_have_attribute("aria-expanded", "true")
    expect(stage.get_by_text(details)).to_be_visible()
    controlled_id = hide.get_attribute("aria-controls")
    assert controlled_id, "Open disclosure must refer to its details"
    expect(stage.locator(f'[id="{controlled_id}"]')).to_contain_text(details)

    page.keyboard.press("Enter")
    expect(show).to_be_focused()
    expect(stage.get_by_text(details)).to_have_count(0)
    page.keyboard.press("Tab")
    expect(dismiss).to_be_focused()
    page.keyboard.press("Space")
    expect(notice).to_have_count(0)
    expect(stage.get_by_role("button", name="Show maintenance notice")).to_be_focused()
    page.keyboard.press("Enter")
    expect(notice).to_be_visible()
    print("Tab order, action, disclosure semantics, dismissal and focus return passed")

    page.locator("#language").click()
    expect(page).to_have_url(urljoin(site, "banner/"))
    expect(article).to_contain_text("详情默认收起")
    expect(notice).to_be_visible()
    article.get_by_role("link", name="在 Playground 中打开").click()
    expect(page).to_have_url(urljoin(site, "playground/?sample=Banner"))
    expect(page.get_by_role("combobox", name="示例")).to_have_value("Banner")
    expect(notice).to_be_visible()
    print("Both documentation pages, Rust example and Playground sample passed")

    page.locator("#source").fill("""import { mount, signal, Text, View } from "nsh";
import { Banner, Button } from "astryx-nsh";

function App() {
  const open = signal(false);
  const requested = signal(false);
  return <View class="p-2 gap-2">
    <Banner
      status="error" title={<Text>Connection lost</Text>} description={<Text>Reconnect immediately.</Text>}
      urgent collapsible={{isOpen: open(), onOpenChange: (next) => requested.set(next)}}
      endContent={<Button label="Apply request" onClick={() => open.set(requested())} />}
    >
      <Text>Check the workspace connection.</Text>
      <Button label="Close details" onClick={() => open.set(false)} />
    </Banner>
    <Banner status="warning" title="Storage warning" collapsible={{defaultIsOpen: true}}>
      <Text>Free disk space.</Text>
    </Banner>
  </View>;
}

mount(App);
""")
    page.locator("#run").click()
    alert = stage.get_by_role("alert")
    expect(alert).to_contain_text("Connection lost")
    expect(alert).to_contain_text("Reconnect immediately.")
    expect(alert.get_by_role("button")).to_have_count(0)
    expect(alert).not_to_contain_text("Check the workspace connection.")
    expect(stage.get_by_text("Free disk space.")).to_be_visible()
    controlled_show = stage.get_by_role("button", name="Show details for Connection lost")
    controlled_show.click()
    expect(controlled_show).to_have_attribute("aria-expanded", "false")
    expect(stage.get_by_text("Check the workspace connection.")).to_have_count(0)
    apply = stage.get_by_role("button", name="Apply request")
    apply.click()
    controlled_hide = stage.get_by_role("button", name="Hide details for Connection lost")
    expect(controlled_hide).to_have_attribute("aria-expanded", "true")
    expect(stage.get_by_text("Check the workspace connection.")).to_be_visible()
    apply.focus()
    page.keyboard.press("Tab")
    expect(controlled_hide).to_be_focused()
    page.keyboard.press("Tab")
    expect(stage.get_by_role("button", name="Close details")).to_be_focused()
    page.keyboard.press("Enter")
    expect(controlled_show).to_be_focused()
    expect(stage.get_by_role("button", name="Close details")).to_have_count(0)
    expect(page.locator("#error")).to_be_hidden()
    page.set_viewport_size({"width": 390, "height": 850})
    expect(stage.get_by_role("button", name="Apply request")).to_be_visible()
    assert stage.evaluate("(stage) => stage.scrollWidth <= stage.clientWidth"), "Narrow preview overflows"
    print("Urgent alert scope, controlled disclosure, focus on external close and narrow layout passed")
    browser.close()
