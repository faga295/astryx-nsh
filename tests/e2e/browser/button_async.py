"""Check promise-backed Button actions, repeat suppression and error recovery."""
import os
from playwright.sync_api import expect, sync_playwright

site = os.environ.get("SITE_URL", "http://127.0.0.1:4173/").rstrip("/") + "/"

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.environ.get("CHROMIUM") or None)
    page = browser.new_page()
    page.goto(site + "en/")
    source = page.locator("#source")
    expect(source).to_be_visible(timeout=30000)
    source.fill('''import { mount, signal, Text, View } from "nsh";
import { Button } from "astryx-nsh";
function App() {
  const calls = signal(0), errors = signal(0);
  let finish: (() => void) | undefined;
  let reject: ((reason: Error) => void) | undefined;
  return <View>
    <Button label="Async save" onClick={() => calls.update(n => n + 1)}
      clickAction={() => new Promise<void>((resolve, fail) => { finish = resolve; reject = fail; })}
      onActionError={() => errors.update(n => n + 1)} />
    <Button label="Complete" onClick={() => finish?.()} />
    <Button label="Reject" onClick={() => reject?.(new Error("expected failure"))} />
    <Text>{`Calls: ${calls()} Errors: ${errors()}`}</Text>
  </View>;
}
mount(App);''')
    page.locator("#run").click()
    stage = page.locator("#stage")
    save = stage.get_by_role("button", name="Async save", exact=True)
    expect(save).to_be_visible()
    status = save.get_by_role("status")
    expect(status).to_have_attribute("aria-live", "polite")
    expect(status).to_have_text("")
    original_region = status.element_handle()
    save.dblclick()
    expect(stage).to_contain_text("Calls: 1 Errors: 0")
    expect(save).to_have_attribute("aria-busy", "true")
    expect(status).to_have_text("Loading")
    save.click()
    expect(stage).to_contain_text("Calls: 1 Errors: 0")
    stage.get_by_role("button", name="Complete", exact=True).click()
    expect(save).not_to_have_attribute("aria-busy", "true")
    expect(status).to_have_text("")
    assert status.evaluate("(e, original) => e === original", original_region)
    save.click()
    expect(stage).to_contain_text("Calls: 2 Errors: 0")
    stage.get_by_role("button", name="Reject", exact=True).click()
    expect(stage).to_contain_text("Calls: 2 Errors: 1")
    expect(save).not_to_have_attribute("aria-busy", "true")
    save.click()
    expect(stage).to_contain_text("Calls: 3 Errors: 1")
    expect(save).to_have_attribute("aria-busy", "true")
    expect(page.locator("#error")).to_be_hidden()
    browser.close()
