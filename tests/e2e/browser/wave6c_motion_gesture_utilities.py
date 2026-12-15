"""Playwright Chromium E2E parity checks for Wave 6-C (#149).

Covers createAnimator, createDragToSnapPoints, createPanGesture,
createReorderable and createSwipe on the real built documentation pages:
interactive controls, drag gestures, snap/drag settle, pan tracking,
reorderable transitions and swipe actions, plus light/dark contrast.
"""

import os
import re
import time
from urllib.parse import urljoin

from playwright.sync_api import expect, sync_playwright

site = os.environ.get("SITE_URL", "http://127.0.0.1:4173/").rstrip("/") + "/"


def wait_ready(page) -> None:
    page.wait_for_selector("#status[data-state='ready']", timeout=30000)
    page.wait_for_timeout(250)


def open_page(page, slug: str):
    page.goto(urljoin(site, f"en/{slug}/"), wait_until="domcontentloaded")
    wait_ready(page)
    return page.locator("#stage")


def set_mode(page, mode: str) -> None:
    page.evaluate(
        f"document.documentElement.dataset.mode = '{mode}';"
        "window.dispatchEvent(new Event('astryx-appearance-change'));"
    )
    page.wait_for_timeout(180)


def expect_text(stage, text: str, timeout: int = 8000) -> None:
    expect(stage).to_contain_text(text, timeout=timeout)


def assert_stage_ok(page, label: str) -> None:
    """Check contrast, pointer cursors and option focusability in both modes."""
    for mode in ("light", "dark"):
        set_mode(page, mode)
        page.wait_for_timeout(120)
        result = page.evaluate(
            """() => {
              const stage = document.querySelector('#stage');
              const err = document.querySelector('#error');
              if (!stage) return { missing: true };
              const interactive = Array.from(stage.querySelectorAll(
                '[role=button],[role=tab],[role=checkbox],[role=switch],[role=radio],[role=option],[role=menuitem],[role=link],[role=slider],a,button'
              ));
              const cursors = new Set(['pointer','grab','grabbing','col-resize','row-resize','ew-resize','ns-resize']);
              const noPointer = [];
              for (const el of interactive) {
                const cs = getComputedStyle(el);
                const r = el.getBoundingClientRect();
                const disabled = el.getAttribute('aria-disabled') === 'true' || Boolean(el.disabled);
                if (!disabled && !cursors.has(cs.cursor) && r.width > 0 && r.height > 0) {
                  noPointer.push((el.getAttribute('aria-label') || el.textContent || '').trim().slice(0, 40));
                }
              }
              const focusableOptions = Array.from(stage.querySelectorAll('[role=option]'))
                .filter(el => el.tabIndex >= 0)
                .map(el => (el.textContent || '').trim().slice(0, 40));
              const dark = document.documentElement.dataset.mode === 'dark';
              const darkBlackText = [];
              if (dark) {
                for (const el of stage.querySelectorAll('span,div,p,a,button')) {
                  const cs = getComputedStyle(el);
                  const r = el.getBoundingClientRect();
                  if (r.width === 0 || r.height === 0) continue;
                  const direct = Array.from(el.childNodes).some(
                    n => n.nodeType === 3 && n.textContent.trim().length > 0
                  );
                  if (!direct) continue;
                  if (cs.color !== 'rgb(0, 0, 0)' && cs.color !== 'rgb(17, 17, 17)') continue;
                  let bgLight = false;
                  let cur = el;
                  while (cur && cur !== stage) {
                    const bg = getComputedStyle(cur).backgroundColor;
                    const m = bg.match(/rgba?\\((\\d+),\\s*(\\d+),\\s*(\\d+)(?:,\\s*([\\d.]+))?\\)/);
                    if (m && (m[4] === undefined || parseFloat(m[4]) > 0.5)) {
                      const lum = 0.2126 * (+m[1]) + 0.7152 * (+m[2]) + 0.0722 * (+m[3]);
                      if (lum > 140) bgLight = true;
                      break;
                    }
                    cur = cur.parentElement;
                  }
                  if (!bgLight) darkBlackText.push((el.textContent || '').trim().slice(0, 40));
                }
              }
              return {
                error: err && !err.hidden ? err.textContent.trim() : '',
                noPointer,
                focusableOptions,
                darkBlackText,
              };
            }"""
        )
        assert not result.get("missing"), f"{label}: missing stage"
        assert result.get("error", "") == "", f"{label} ({mode}) error: {result.get('error')}"
        assert result.get("noPointer") == [], f"{label} ({mode}) noPointer: {result.get('noPointer')}"
        assert result.get("focusableOptions") == [], f"{label} ({mode}) focusableOptions: {result.get('focusableOptions')}"
        assert result.get("darkBlackText") == [], f"{label} ({mode}) darkBlackText: {result.get('darkBlackText')}"
    set_mode(page, "light")


def touch_drag(page, x1: float, y1: float, x2: float, y2: float, steps: int = 12, hold: float = 0.02) -> None:
    client = page.context.new_cdp_session(page)
    client.send(
        "Input.dispatchTouchEvent",
        {"type": "touchStart", "touchPoints": [{"x": x1, "y": y1, "id": 1}]},
    )
    for step in range(1, steps + 1):
        time.sleep(hold)
        t = step / steps
        client.send(
            "Input.dispatchTouchEvent",
            {
                "type": "touchMove",
                "touchPoints": [{"x": x1 + (x2 - x1) * t, "y": y1 + (y2 - y1) * t, "id": 1}],
            },
        )
    client.send("Input.dispatchTouchEvent", {"type": "touchEnd", "touchPoints": []})
    client.detach()


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.environ.get("CHROMIUM") or None)
    context = browser.new_context(
        viewport={"width": 1280, "height": 900},
        has_touch=True,
        timezone_id="UTC",
    )
    page = context.new_page()
    page_errors = []
    page.on("pageerror", lambda err: page_errors.append(str(err)))

    # ---------------------------------------------------------------------
    # Navigation: all five utilities are linked in the Utilities sidebar group
    # ---------------------------------------------------------------------
    stage = open_page(page, "create-animator")
    nav_html = page.locator("#nav-panel").inner_html()
    for slug in (
        "create-animator",
        "create-drag-to-snap-points",
        "create-pan-gesture",
        "create-reorderable",
        "create-swipe",
    ):
        assert f"{slug}/" in nav_html, f"missing sidebar navigation link for {slug}"
    assert "Utilities" in page.locator("#nav-panel").inner_text()

    # ---------------------------------------------------------------------
    # createAnimator: animate, fling, shift, reset and dark/light contrast
    # ---------------------------------------------------------------------
    card = stage.get_by_text("Animated card", exact=True)
    before = card.bounding_box()
    assert before, "animator card missing"
    stage.get_by_role("button", name="Animate").click()
    expect_text(stage, "Settled at target")
    expect_text(stage, "Snapshot: x 92")
    expect_text(stage, "scale 1.16")
    expect_text(stage, "rotate 8°")
    page.wait_for_timeout(250)
    after = card.bounding_box()
    assert after and after["x"] > before["x"] + 40, (before, after)
    stage.get_by_role("button", name="Return").click()
    expect_text(stage, "At rest")
    expect_text(stage, "Snapshot: x 0 · y 0 · scale 1.00 · rotate 0°")
    page.wait_for_timeout(250)
    returned = card.bounding_box()
    assert returned and abs(returned["x"] - before["x"]) < 2, (before, returned)
    stage.get_by_role("button", name="Shift").click()
    expect_text(stage, "Shifted y +8")
    expect_text(stage, "y 8")
    stage.get_by_role("button", name="Fling").click()
    expect_text(stage, "Coast ended", timeout=12000)
    stage.get_by_role("button", name="Reset").click()
    expect_text(stage, "At rest")
    expect_text(stage, "Snapshot: x 0 · y 0 · scale 1.00 · rotate 0°")
    page.wait_for_timeout(300)
    reset_box = card.bounding_box()
    assert reset_box and abs(reset_box["x"] - before["x"]) < 2, (before, reset_box)
    # A decay started mid-spring coasts from the on-screen position rather
    # than jumping back to rest or ahead to the spring target.
    stage.get_by_role("button", name="Animate").click()
    page.wait_for_timeout(120)
    mid = card.bounding_box()
    assert mid and mid["x"] > before["x"] + 1, (before, mid)
    stage.get_by_role("button", name="Fling").click()
    page.wait_for_timeout(30)
    after_fling = card.bounding_box()
    assert after_fling and after_fling["x"] >= mid["x"] - 3, (mid, after_fling)
    expect_text(stage, "Coast ended", timeout=12000)
    stage.get_by_role("button", name="Reset").click()
    expect_text(stage, "At rest")
    assert_stage_ok(page, "create-animator")

    # ---------------------------------------------------------------------
    # createDragToSnapPoints: settleTo buttons and slow drag settle
    # ---------------------------------------------------------------------
    stage = open_page(page, "create-drag-to-snap-points")
    drag_card = stage.get_by_text("Drag me", exact=True)
    base = drag_card.bounding_box()
    assert base, "snap card missing"
    stage.get_by_role("button", name="Settle 2").click()
    expect_text(stage, "Settled on 2")
    page.wait_for_timeout(250)
    box = drag_card.bounding_box()
    assert box and abs((box["y"] - base["y"]) - 110) <= 3, (base, box)
    stage.get_by_role("button", name="Settle 0").click()
    expect_text(stage, "Settled on 0")
    page.wait_for_timeout(250)
    box = drag_card.bounding_box()
    assert box and abs(box["y"] - base["y"]) <= 2, (base, box)
    # Slow vertical drag: no flick, settles on the nearest middle snap point.
    x = base["x"] + 70
    y = base["y"] + base["height"] / 2
    page.mouse.move(x, y)
    page.mouse.down()
    for step in range(1, 29):
        time.sleep(0.018)
        page.mouse.move(x, y + (70 * step) / 28)
    page.mouse.up()
    expect_text(stage, "Settled on 1", timeout=9000)
    page.wait_for_timeout(250)
    box = drag_card.bounding_box()
    assert box and abs((box["y"] - base["y"]) - 55) <= 4, (base, box)
    assert_stage_ok(page, "create-drag-to-snap-points")

    # ---------------------------------------------------------------------
    # createPanGesture: x-axis drag, axis filtering, velocity and reset
    # ---------------------------------------------------------------------
    stage = open_page(page, "create-pan-gesture")
    pan_card = stage.get_by_text("Drag me sideways", exact=True)
    pan_base = pan_card.bounding_box()
    assert pan_base, "pan card missing"
    px = pan_base["x"] + 30
    py = pan_base["y"] + pan_base["height"] / 2
    page.mouse.move(px, py)
    page.mouse.down()
    page.mouse.move(px + 70, py, steps=8)
    page.mouse.up()
    expect_text(stage, "State: ended ")
    assert "velocity 0 px/s" not in stage.inner_text(), "release velocity should be tracked"
    moved = pan_card.bounding_box()
    assert moved, "pan card missing after drag"
    delta = round(moved["x"] - pan_base["x"])
    assert delta >= 40, (pan_base, moved)
    match = re.search(r"State: ended (-?\d+)px", stage.inner_text())
    assert match and abs(int(match.group(1)) - delta) <= 1, (match, delta, stage.inner_text())
    ended_status = f"State: ended {match.group(1)}px"
    # A vertical drag is filtered out by the x axis lock.
    mx = moved["x"] + 30
    my = moved["y"] + moved["height"] / 2
    page.mouse.move(mx, my)
    page.mouse.down()
    page.mouse.move(mx, my + 45, steps=6)
    page.mouse.up()
    page.wait_for_timeout(150)
    expect_text(stage, ended_status)
    stage.get_by_role("button", name="Reset position").click()
    expect_text(stage, "State: idle")
    page.wait_for_timeout(150)
    reset_pan = pan_card.bounding_box()
    assert reset_pan and abs(reset_pan["x"] - pan_base["x"]) <= 2, (pan_base, reset_pan)
    assert_stage_ok(page, "create-pan-gesture")

    # ---------------------------------------------------------------------
    # createReorderable: keyboard mode, boundaries, drag drop and cancel
    # ---------------------------------------------------------------------
    stage = open_page(page, "create-reorderable")
    expect_text(stage, "Order: alpha, beta, gamma, delta")
    stage.get_by_role("button", name="Reorder alpha").click()
    expect_text(stage, "Status: alpha, cannot be moved")
    stage.get_by_role("button", name="Reorder beta").click()
    expect_text(stage, "Status: beta, position 2 of 4")
    stage.get_by_role("button", name="Move down").click()
    expect_text(stage, "Order: alpha, gamma, beta, delta")
    expect_text(stage, "Last move: beta → position 3")
    expect_text(stage, "Status: beta, position 3 of 4, after gamma, before delta")
    stage.get_by_role("button", name="Done").click()
    expect_text(stage, "Status: beta, reorder mode ended at beta, position 3 of 4")
    stage.get_by_role("button", name="Drag beta down").click()
    expect_text(stage, "Order: alpha, gamma, delta, beta")
    expect_text(stage, "Last move: beta → position 4")
    stage.get_by_role("button", name="Cancel beta drag").click()
    expect_text(stage, "Order: alpha, gamma, delta, beta")
    expect_text(stage, "Status: beta, move cancelled, at beta, position 4 of 4")
    assert_stage_ok(page, "create-reorderable")

    # ---------------------------------------------------------------------
    # createSwipe: reveal actions, tap action, commit swipe and dark mode
    # ---------------------------------------------------------------------
    stage = open_page(page, "create-swipe")
    expect_text(stage, "Result: No swipe action yet")
    inbox = stage.get_by_text("Inbox", exact=True).first
    box = inbox.bounding_box()
    assert box, "Inbox row missing"
    y = box["y"] + box["height"] / 2
    touch_drag(page, box["x"] + 100, y, box["x"] + 220, y, steps=10)
    archive = stage.get_by_role("button", name="Archive")
    expect(archive).to_be_visible(timeout=5000)
    archive.click()
    expect_text(stage, "Result: archive for inbox", timeout=6000)
    notif = stage.get_by_text("Notification", exact=True).first
    nbox = notif.bounding_box()
    assert nbox, "Notification row missing"
    ny = nbox["y"] + nbox["height"] / 2
    touch_drag(page, nbox["x"] + 140, ny, nbox["x"] - 220, ny, steps=12)
    expect_text(stage, "Result: remove for notif", timeout=9000)
    assert_stage_ok(page, "create-swipe")

    assert not page_errors, f"page errors: {page_errors}"
    browser.close()
    print(
        "Wave 6-C motion/gesture utilities passed: createAnimator, "
        "createDragToSnapPoints, createPanGesture, createReorderable and createSwipe "
        "interactions, navigation and light/dark contrast."
    )
