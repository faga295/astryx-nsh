"""Only a single vertical finger drag in the results returns focus to the sheet."""
from playwright.sync_api import expect

from helpers.installed_sample import installed_sample

with installed_sample("tests/e2e/fixtures/TokenizerSheetSearch.tsx", touch=True) as page:
    page.get_by_role("button", name="Directory", exact=True, expanded=False).click()
    dialog = page.get_by_role("dialog", name="Directory")
    search = dialog.get_by_role("textbox", name="Search Directory")
    search.fill("member")
    row = dialog.get_by_role("checkbox", name="Member 2", exact=True)
    expect(row).to_be_visible()
    row.scroll_into_view_if_needed()
    bounds = row.bounding_box()
    x = round(bounds["x"] + bounds["width"] / 2)
    y = round(bounds["y"] + bounds["height"] / 2)
    cdp = page.context.new_cdp_session(page)
    scroller = row.evaluate_handle("""el => {
        while (el && !(el.scrollHeight > el.clientHeight && /auto|scroll/.test(getComputedStyle(el).overflowY))) {
            el = el.parentElement;
        }
        return el;
    }""")
    assert scroller.evaluate("el => { el.scrollTop = 40; return el.scrollTop > 0; }")
    expect(search).to_be_focused()
    scroller.evaluate("el => { el.scrollTop = 0; }")
    page.mouse.move(x, y)
    page.mouse.down()
    page.mouse.move(x, y + 12, steps=3)
    page.mouse.up()
    expect(search).to_be_focused()

    def touch(event, *points):
        cdp.send("Input.dispatchTouchEvent", {
            "type": event,
            "touchPoints": [dict(x=x+dx, y=y+dy, id=i+1) for i, (dx, dy) in enumerate(points)],
        })

    touch("touchStart", (0, 0))
    touch("touchMove", (10, 0))
    expect(search).to_be_focused()
    touch("touchCancel")
    touch("touchStart", (0, 0))
    touch("touchMove", (0, 7))
    expect(search).to_be_focused()
    touch("touchCancel")
    touch("touchStart", (0, 0), (25, 0))
    touch("touchMove", (0, -12), (25, -12))
    expect(search).to_be_focused()
    touch("touchCancel")
    touch("touchStart", (0, 0))
    touch("touchMove", (0, -8))
    expect(search).not_to_be_focused()
    assert dialog.evaluate("""dialog => {
        const focused = dialog.ownerDocument.activeElement;
        return dialog.contains(focused) && focused.contains(dialog.querySelector('input'))
            && focused.contains(dialog.querySelector('[role=list]')) && focused.tabIndex === -1;
    }""")
    touch("touchMove", (0, -35))
    touch("touchMove", (0, -70))
    touch("touchEnd")
    page.wait_for_function("el => el.scrollTop > 0", arg=scroller)
    expect(search).to_have_value("member")
    expect(dialog.get_by_role("checkbox", name="Member 1", exact=True)).to_be_checked()
    search.focus()
    heading = dialog.get_by_role("heading", name="Directory").bounding_box()
    x = round(heading["x"] + heading["width"] / 2)
    y = round(heading["y"] + heading["height"] / 2)
    touch("touchStart", (0, 0))
    touch("touchMove", (0, 30))
    touch("touchMove", (0, 160))
    touch("touchEnd")
    expect(dialog).to_have_count(0)
print("A vertical finger drag moved focus to the panel and preserved the query and selection.")
