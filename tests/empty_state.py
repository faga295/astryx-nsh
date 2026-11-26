"""Verify empty state in the built Chromium playground."""

import os
import re
from urllib.parse import urljoin

from playwright.sync_api import expect, sync_playwright

site_url = os.environ.get("SITE_URL", "http://127.0.0.1:4173/").rstrip("/") + "/"

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.environ.get("CHROMIUM") or None)
    page = browser.new_page(viewport={"width": 1380, "height": 900})
    stage = page.locator("#stage")
    source = page.locator("#source")
    run = page.locator("#run")

    page.goto(urljoin(site_url, "en/empty-state/"))
    title = stage.get_by_role("heading", name="No matching projects", level=2)
    expect(title).to_be_visible(timeout=30000)
    expect(stage.get_by_role("img", name="Search illustration")).to_have_count(0)
    expect(stage.get_by_text("⌕", exact=True)).to_be_visible()
    expect(stage.locator(".nsh-live")).to_have_text("")
    clear = stage.get_by_role("button", name=re.compile(r"^(Clear filters|清除筛选)$"))
    restore = stage.get_by_role("button", name=re.compile(r"^(Restore filters|恢复筛选)$"))
    assert abs(clear.bounding_box()["y"] - restore.bounding_box()["y"]) < 1
    assert clear.bounding_box()["x"] < restore.bounding_box()["x"]
    standard_title_height = title.bounding_box()["height"]
    source.focus()
    page.keyboard.press("Tab")
    expect(clear).to_be_focused()
    page.keyboard.press("Space")
    compact_title = stage.get_by_role("heading", name="还没有项目", level=2)
    expect(compact_title).to_be_visible()
    assert compact_title.bounding_box()["height"] < standard_title_height
    expect(stage.locator(".nsh-live")).to_have_text("还没有项目 创建项目后，它会显示在这里。")
    assert clear.bounding_box()["y"] + clear.bounding_box()["height"] < restore.bounding_box()["y"]
    expect(clear).to_be_focused()
    page.keyboard.press("Tab")
    expect(restore).to_be_focused()
    page.keyboard.press("Enter")
    expect(title).to_be_visible()
    expect(restore).to_be_focused()
    expect(stage.locator(".nsh-live")).to_have_text("No matching projects Clear the filters to see all projects.")
    page.get_by_role("link", name="中文", exact=True).click()
    expect(page).to_have_url(urljoin(site_url, "empty-state/"))
    expect(page.locator("#description")).to_contain_text("紧凑布局")
    expect(page.locator("#article")).to_contain_text("EmptyStateProps")
    page.get_by_role("link", name="在 Playground 中打开").click()
    expect(page.locator("#sample")).to_have_value("EmptyState")
    expect(title).to_be_visible()

    source.fill('''import { View, mount, signal } from "nsh";
import { Button, EmptyState } from "astryx-nsh";
mount(() => {
  const show = signal(false);
  return <View>
    <EmptyState title="No files" />
    <Button label="Show results" onClick={() => show.set(true)} />
    {show() && <EmptyState title="No results" announceOnMount />}
  </View>;
});''')
    run.click()
    expect(stage.get_by_role("heading", name="No files", level=3)).to_be_visible()
    expect(stage.get_by_role("button")).to_have_count(1)
    expect(stage.locator(".nsh-live")).to_have_text("")
    stage.get_by_role("button", name="Show results").click()
    expect(stage.get_by_role("heading", name="No results", level=3)).to_be_visible()
    expect(stage.locator(".nsh-live")).to_have_text("No results")
    print("EmptyState default and compact layout, heading levels, decorative icon, focus, announcements and bilingual docs passed")

    browser.close()
