"""Playwright Chromium E2E regressions for Wave 5-A (#160, #121, #181, #122, #182, #126, #183)."""

import os
import re
from urllib.parse import unquote, urljoin

from playwright.sync_api import expect, sync_playwright

SITE_URL = os.environ.get("SITE_URL", "http://127.0.0.1:4173/").rstrip("/") + "/"


def wait_ready(page) -> None:
    page.wait_for_selector("#status[data-state='ready']", timeout=30000)


def is_neutral_accent_muted(bg: str, dark: bool = False) -> bool:
    match = re.fullmatch(
        r"rgba\((\d+),\s*(\d+),\s*(\d+),\s*([0-9.]+)\)",
        bg.strip(),
    )
    if not match:
        return False
    red, green, blue = int(match.group(1)), int(match.group(2)), int(match.group(3))
    alpha = float(match.group(4))
    if dark:
        return (red, green, blue) == (255, 255, 255) and 0.03 <= alpha <= 0.06
    return (red, green, blue) == (0, 0, 0) and 0.04 <= alpha <= 0.07


def set_mode(page, mode: str) -> None:
    page.evaluate(
        f"document.documentElement.dataset.mode = '{mode}';"
        "window.dispatchEvent(new Event('astryx-appearance-change'));"
    )
    page.wait_for_timeout(150)


def run_source(page, code: str) -> None:
    if page.url.rstrip("/").endswith("/en/playground"):
        page.goto("about:blank")
    page.goto(urljoin(SITE_URL, "en/playground/"), wait_until="load", timeout=30000)
    source = page.locator("#source")
    expect(source).to_be_visible(timeout=30000)
    source.fill(code)
    page.locator("#run").click()
    wait_ready(page)
    page.wait_for_timeout(180)


def css(el, prop: str):
    return el.evaluate("(el, prop) => getComputedStyle(el)[prop]", prop)


def ui_scale(page) -> float:
    root = page.evaluate("parseFloat(getComputedStyle(document.documentElement).fontSize) || 16")
    return round(root / 16.0 * 100.0) / 100.0


def assert_text_metrics(el, page, size: float, leading: float, label: str) -> None:
    scale = ui_scale(page)
    fs = float(css(el, "fontSize").replace("px", ""))
    lh = float(css(el, "lineHeight").replace("px", ""))
    assert abs(fs - size * scale) <= 0.4, f"{label}: font-size expected ~{size}px (scaled {size * scale}), got {fs}"
    assert abs(lh - leading * scale) <= 0.5, f"{label}: line-height expected ~{leading}px (scaled {leading * scale}), got {lh}"


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.environ.get("CHROMIUM") or None)
    context = browser.new_context(
        viewport={"width": 1280, "height": 900},
        timezone_id="UTC",
        permissions=["clipboard-read", "clipboard-write"],
    )
    page = context.new_page()
    stage = page.locator("#stage")

    # 1) #160 Icon/Link/Heading/Text/Blockquote/Code/Kbd + #126 Kbd macOS web mod
    page.goto(urljoin(SITE_URL, "en/kbd/"))
    wait_ready(page)
    stage = page.locator("#stage")
    expect(stage.get_by_text("⌘", exact=True)).to_be_visible()
    expect(stage.locator("[role=img][aria-label='Command + K']")).to_be_visible()
    keycap = stage.locator("kbd").first
    if keycap.count() == 0:
        keycap = stage.locator("span").filter(has_text="K").first
    kbd_metrics = page.evaluate(
        """() => {
            const root = document.querySelector('#stage [role=img]');
            return [root, ...root.querySelectorAll('*')].map(el => {
                const cs = getComputedStyle(el);
                return {radius: cs.borderTopLeftRadius, weight: cs.fontWeight,
                        lineHeight: cs.lineHeight, userSelect: cs.userSelect,
                        text: el.textContent.trim()};
            });
        }"""
    )
    keycaps = [c for c in kbd_metrics if c["radius"] == "6px" and c["text"] in ("⌘", "K")]
    assert keycaps, kbd_metrics
    assert all(c["lineHeight"] == "20px" and c["userSelect"] == "none" for c in keycaps), keycaps
    runs = page.evaluate(
        """() => Array.from(document.querySelectorAll('#stage [role=img] span')).map(el => getComputedStyle(el).fontWeight)"""
    )
    assert runs and all(w == "500" for w in runs), runs

    page.goto(urljoin(SITE_URL, "en/blockquote/"))
    wait_ready(page)
    stage = page.locator("#stage")
    expect(stage.locator("blockquote")).to_have_count(2)
    quote = stage.locator("blockquote").first
    quote_border = quote.locator("> .nsh-border")
    assert css(quote_border, "borderLeftWidth") == "2px"
    assert css(quote_border, "borderLeftColor") == "rgb(212, 212, 212)"
    quote_content = quote.locator("> div").nth(1)
    qb, cb = quote.bounding_box(), quote_content.bounding_box()
    assert qb and cb and abs((cb["x"] - qb["x"]) - 18) <= 1, (qb, cb)
    quote_body = quote.get_by_text("Design is not just", exact=False).first
    quote_lh = float(css(quote_body, "lineHeight").replace("px", ""))
    quote_fs = float(css(quote_body, "fontSize").replace("px", ""))
    cite = stage.locator("blockquote").nth(1).get_by_text("Steve Jobs", exact=True)
    cite_lh = float(css(cite, "lineHeight").replace("px", ""))
    cite_fs = float(css(cite, "fontSize").replace("px", ""))
    assert abs(quote_lh - 20 * quote_fs / 14) <= 0.8, (quote_lh, quote_fs)
    assert abs(cite_lh - 20 * cite_fs / 12) <= 0.8, (cite_lh, cite_fs)
    assert abs(cite_lh - quote_lh) <= 0.6 and cite_fs < quote_fs, (cite_lh, quote_lh, cite_fs, quote_fs)

    page.goto(urljoin(SITE_URL, "en/link/"))
    wait_ready(page)
    stage = page.locator("#stage")
    link = stage.locator("a, [role=link]").first
    assert css(link, "transitionDuration") not in ("0s", "")
    assert "color" in css(link, "transitionProperty")
    assert css(link, "cursor") == "pointer"

    run_source(
        page,
        """import { mount, View } from "nsh";
import { Blockquote, Code, Heading, Icon, Link, Text } from "astryx-nsh";
mount(() => (
  <View class="p-6">
    <View testID="icon-drag"><Icon icon="drag" variant="filled" size="sm" /></View>
    <Link href="#off" isDisabled>DisabledLink</Link>
    <Heading level={2}>DefaultHeading</Heading>
    <Text as="label" color="brand" wordBreak="break-all">CustomLabel</Text>
    <Blockquote cite="Author">Quote</Blockquote>
    <View class="flex-row items-center h-10"><Code>inline</Code></View>
  </View>
));""",
    )
    stage = page.locator("#stage")
    expect(stage.locator("[data-testid='icon-drag'] img, [data-testid='icon-drag'] svg")).to_have_count(1)
    disabled_link = stage.locator("[role=link][aria-label='DisabledLink'], [role=link]").filter(has_text="DisabledLink").first
    expect(disabled_link).to_have_attribute("tabindex", "0")
    expect(disabled_link).to_have_attribute("aria-disabled", "true")
    assert css(disabled_link, "cursor") == "default"
    assert css(disabled_link, "opacity") == "0.5"
    heading = stage.locator("h2").first
    box = heading.bounding_box()
    assert box is not None and box["width"] >= 320, box
    assert css(heading, "display") in ("block", "flex")
    expect(stage.get_by_text("CustomLabel", exact=True)).to_be_visible()
    # Code respects parent flex centering.
    code_box = stage.get_by_text("inline", exact=True).bounding_box()
    assert code_box is not None

    # 2) #121/#181 Item/List/MetadataList/TreeList geometry, transitions, markers
    page.goto(urljoin(SITE_URL, "en/item/"))
    wait_ready(page)
    stage = page.locator("#stage")
    set_mode(page, "light")
    selected_row = stage.locator("[role=button]").filter(has_text="design-spec.pdf").first
    scale = ui_scale(page)
    selected_box = selected_row.bounding_box()
    expected_balanced = 16 + 40 * scale
    assert selected_box is not None and abs(selected_box["height"] - expected_balanced) <= 2, (selected_box, expected_balanced)
    assert css(selected_row, "borderTopLeftRadius") == "10px"
    selected_bg = css(selected_row, "backgroundColor")
    assert is_neutral_accent_muted(selected_bg), selected_bg
    assert "0.095s" in css(selected_row, "transitionDuration") or "0.125s" in css(selected_row, "transitionDuration"), css(selected_row, "transitionDuration")
    compact_row = stage.locator("[role=button]").filter(has_text="Compact menu item").first
    compact_box = compact_row.bounding_box()
    expected_compact = 8 + 20 * scale
    assert compact_box is not None and abs(compact_box["height"] - expected_compact) <= 2, (compact_box, expected_compact)
    desc = stage.get_by_text("Modified 2 hours ago", exact=True).first
    set_mode(page, "dark")
    expect(selected_row).to_have_css(
        "background-color",
        re.compile(r"^rgba\(255,\s*255,\s*255,\s*0\.0(?:[3-5]\d*|60*)\)$"),
    )
    assert css(desc, "color") == "rgb(198, 198, 198)", css(desc, "color")
    set_mode(page, "light")

    page.goto(urljoin(SITE_URL, "en/list/"))
    wait_ready(page)
    stage = page.locator("#stage")
    rows = stage.locator("li")
    assert rows.count() >= 3
    assert not stage.get_by_text("•").count(), "List must render geometric markers, not Unicode bullets"

    run_source(
        page,
        """import { mount, View } from "nsh";
import { List, ListItem, MetadataList, MetadataListItem, Text, TreeList } from "astryx-nsh";
mount(() => (
  <View class="p-6 flex-col gap-4">
    <List listStyle="square">
      <ListItem label="SquareA" onClick={() => {}} />
      <ListItem label="SquareB" onClick={() => {}} />
    </List>
    <List listStyle="decimal">
      <ListItem label="First" onClick={() => {}} />
      <ListItem label="Second" onClick={() => {}} />
    </List>
    <MetadataList title={<Text>MetaTitle</Text>} maxNumOfItems={2}>
      <View testID="meta-1"><MetadataListItem label="Name"><Text>MetadataList</Text></MetadataListItem></View>
      <View testID="meta-2"><MetadataListItem label="Status"><Text>Active</Text></MetadataListItem></View>
      <View testID="meta-3"><MetadataListItem label="Owner"><Text>Joey</Text></MetadataListItem></View>
    </MetadataList>
    <TreeList
      header={<Text>TreeHeader</Text>}
      items={[
        {id: "src", label: "src", isExpanded: true, children: [
          {id: "app", label: "App.tsx", onClick: () => {}},
          {id: "index", label: "index.tsx", onClick: () => {}},
        ]},
        {id: "sel", label: "SelectedTree", description: "TreeDesc", isSelected: true, onClick: () => {}},
      ]}
    />
  </View>
));""",
    )
    stage = page.locator("#stage")
    # List: 2px gap, row height ~56, transition and pointer; geometric 6x6 marker inside row.
    row_a = stage.locator("[role=button]").filter(has_text="SquareA").first
    row_b = stage.locator("[role=button]").filter(has_text="SquareB").first
    a_box, b_box = row_a.bounding_box(), row_b.bounding_box()
    assert a_box and b_box
    scale = ui_scale(page)
    assert abs(a_box["height"] - (16 + 20 * scale)) <= 2, (a_box, scale)
    assert abs(b_box["y"] - (a_box["y"] + a_box["height"]) - 2) <= 1.2, (a_box, b_box)
    assert "0.095s" in css(row_a, "transitionDuration") or "0.125s" in css(row_a, "transitionDuration")
    assert css(row_a, "cursor") == "pointer"
    square_marker = row_a.locator("div").evaluate_all(
        """els => els.map(el => {
            const r = el.getBoundingClientRect(); const cs = getComputedStyle(el);
            return {w: r.width, h: r.height, bg: cs.backgroundColor, radius: cs.borderTopLeftRadius};
        }).filter(x => Math.abs(x.w - 6) < 0.6 && Math.abs(x.h - 6) < 0.6)"""
    )
    assert square_marker, "Square list marker must be a 6x6 geometric box"
    decimal_number = stage.get_by_text("1.", exact=True)
    expect(decimal_number).to_be_visible()
    assert css(decimal_number, "fontVariantNumeric") == "tabular-nums"
    # Metadata: 24px rows, shared value alignment, 500 label weight, 12px title margin, pointer toggle.
    m1 = stage.locator("[data-testid='meta-1']").bounding_box()
    m2 = stage.locator("[data-testid='meta-2']").bounding_box()
    assert m1 and m2 and abs(m1["height"] - 24) <= 1 and abs(m2["height"] - 24) <= 1, (m1, m2)
    v1 = stage.get_by_text("MetadataList", exact=True).bounding_box()
    v2 = stage.get_by_text("Active", exact=True).bounding_box()
    assert v1 and v2 and abs(v1["x"] - v2["x"]) <= 0.7, (v1, v2)
    name = stage.get_by_text("Name", exact=True)
    assert css(name, "fontWeight") == "500"
    title_box = stage.get_by_text("MetaTitle", exact=True).bounding_box()
    assert title_box and m1 and abs(m1["y"] - (title_box["y"] + title_box["height"]) - 12) <= 1.5, (title_box, m1)
    toggle = stage.get_by_role("button", name="Show more")
    assert css(toggle, "cursor") == "pointer"
    toggle_box = toggle.bounding_box()
    toggle_text = stage.get_by_text("Show more", exact=True)
    toggle_text_box = toggle_text.bounding_box()
    assert toggle_box and toggle_text_box
    assert abs((toggle_text_box["y"] - toggle_box["y"]) - 8) <= 1.5, (toggle_box, toggle_text_box)
    assert abs((toggle_box["height"] - toggle_text_box["height"]) - 16) <= 2, (toggle_box, toggle_text_box)
    assert css(toggle_text, "fontWeight") == "500"
    assert_text_metrics(toggle_text, page, 14, 20, "Metadata toggle")
    # TreeList: 16px secondary chevron, rotation transition, pointer rows, 10px radius, selected fill, no horizontal ticks.
    tree_row = stage.locator("[role=treeitem]").filter(has_text="SelectedTree").first
    tree_surface = tree_row.locator("div").evaluate_all(
        """els => els.map(el => {
            const cs = getComputedStyle(el);
            return {radius: cs.borderTopLeftRadius, cursor: cs.cursor, bg: cs.backgroundColor};
        }).find(x => x.radius === '10px' && /^rgba\(0,\s*0,\s*0,\s*0\.0(?:[4-6]\d*|70*)\)$/.test(x.bg))"""
    )
    assert tree_surface is not None, "Selected TreeList row must be a rounded 10px accent-muted surface"
    assert tree_surface["cursor"] == "pointer", tree_surface
    tree_desc = stage.get_by_text("TreeDesc", exact=True)
    assert_text_metrics(tree_desc, page, 12, 20, "TreeList description")
    toggle_btn = stage.get_by_role("button", name="Toggle children").first
    assert css(toggle_btn, "cursor") == "pointer"
    chevron = toggle_btn.locator("img, svg, canvas").first
    cbox = chevron.bounding_box()
    assert cbox and abs(cbox["width"] - 16) <= 0.5 and abs(cbox["height"] - 16) <= 0.5, cbox
    chevron_info = chevron.evaluate(
        """img => {
            const src = img.getAttribute('src') || '';
            let el = img.parentElement, transform = 'none', duration = '0s';
            while (el && el.id !== 'stage') {
                const cs = getComputedStyle(el);
                if (cs.transform !== 'none') { transform = cs.transform; duration = cs.transitionDuration; }
                el = el.parentElement;
            }
            return {src, transform, duration};
        }"""
    )
    assert "6a6a6a" in chevron_info["src"].lower() or "9e9e9e" in chevron_info["src"].lower(), chevron_info
    assert chevron_info["transform"] not in ("none", "matrix(1, 0, 0, 1, 0, 0)"), chevron_info
    assert "0.125s" in chevron_info["duration"], chevron_info
    horizontal_ticks = stage.evaluate(
        """() => Array.from(document.querySelectorAll('#stage div')).filter(el => {
            const r = el.getBoundingClientRect();
            return Math.abs(r.height - 1) < 0.3 && Math.abs(r.width - 9) < 0.5;
        }).length"""
    )
    assert horizontal_ticks == 0, "TreeList guides must not render horizontal branch ticks"
    tree_header = stage.get_by_text("TreeHeader", exact=True).bounding_box()
    first_item = stage.locator("[role=treeitem]").first.bounding_box()
    assert tree_header and first_item and abs(first_item["y"] - (tree_header["y"] + tree_header["height"]) - 8) <= 2, (tree_header, first_item)

    # Dark selected TreeList description contrast lift.
    set_mode(page, "dark")
    assert css(tree_desc, "color") == "rgb(198, 198, 198)", css(tree_desc, "color")
    set_mode(page, "light")

    # 3) #122/#182 Table geometry, header color/weight, sort aria-sort, Card bleed, toolbar
    page.goto(urljoin(SITE_URL, "en/table/"))
    wait_ready(page)
    stage = page.locator("#stage")
    rows = stage.locator("[role=row]")
    assert rows.count() >= 4
    header = rows.first
    body_last = rows.nth(rows.count() - 1)
    assert abs(header.bounding_box()["height"] - 36) <= 2.5, header.bounding_box()
    assert abs(body_last.bounding_box()["height"] - 36) <= 2.5, body_last.bounding_box()
    table_host = stage.locator("[role=table]").first
    table_box = table_host.bounding_box()
    assert table_box and 140 <= table_box["height"] <= 150, table_box
    header_cell = header.locator("[role=columnheader]").first
    header_text = header_cell.get_by_text("Name", exact=True).first
    assert css(header_text, "fontWeight") == "600"
    assert css(header_text, "color") == "rgb(71, 71, 71)"
    header_border = header_cell.locator("> .nsh-border")
    assert css(header_border, "borderBottomWidth") == "1px"
    last_cell = body_last.locator("[role=cell]").first
    assert css(last_cell, "borderBottomWidth") == "0px", css(last_cell, "borderBottomWidth")
    # Card bleed: table reaches the Card's edges (within its 1px border).
    assert 596 <= table_box["width"] <= 600, table_box

    run_source(
        page,
        """import { mount, signal, Text, View } from "nsh";
import { Table, TableSelectionToolbar, useTableSortable } from "astryx-nsh";
const data = [
  { id: "1", name: "Alice", age: 30 },
  { id: "2", name: "Bob", age: 25 },
  { id: "3", name: "Cara", age: 35 },
];
const columns = [
  { key: "name", header: "Name", sortable: true },
  { key: "age", header: "Age", sortable: true, align: "end" },
];
mount(() => {
  const sort = signal([{ sortKey: "name", direction: "ascending" }]);
  const count = signal(2);
  return (
    <View class="p-5 flex-col gap-4">
      <Table
        label="People table"
        data={data}
        idKey="id"
        columns={columns}
        hasHover
        isStriped
        dividers="none"
        plugins={{ sort: useTableSortable({ sort: sort(), onSortChange: v => sort.set(v) }) }}
      />
      <TableSelectionToolbar
        dividers={["bottom"]}
        selection={{
          selectedCount: count(),
          hasSelection: count() > 0,
          clearSelection: () => count.set(0),
        }}
      />
      <Text>{`Sel=${count()}`}</Text>
    </View>
  );
});""",
    )
    stage = page.locator("#stage")
    sortable_button = stage.get_by_role("button", name="Age", exact=True)
    assert css(sortable_button, "cursor") == "pointer"
    name_th = stage.locator("[role=columnheader]").filter(has_text="Name").first
    age_th = stage.locator("[role=columnheader]").filter(has_text="Age").first
    expect(name_th).to_have_attribute("aria-sort", "ascending")
    sortable_button.click()
    page.wait_for_timeout(180)
    expect(age_th).to_have_attribute("aria-sort", "ascending")
    expect(name_th).not_to_have_attribute("aria-sort", "ascending")
    sortable_button.click()
    page.wait_for_timeout(180)
    expect(age_th).to_have_attribute("aria-sort", "descending")
    assert "0.125s" in css(stage.locator("[role=row]").nth(1), "transitionDuration")
    count_text = stage.get_by_text("2 selected", exact=True)
    assert_text_metrics(count_text, page, 14, 20, "TableSelectionToolbar count")
    clear_btn = stage.get_by_role("button", name="Unselect All")
    count_box = count_text.bounding_box()
    clear_box = clear_btn.bounding_box()
    assert count_box and clear_box
    gap = clear_box["x"] - (count_box["x"] + count_box["width"])
    assert abs(gap - 4) <= 1.5, f"Toolbar end lane must use Toolbar gap (4px), got {gap!r}"
    stage.get_by_role("button", name="Unselect All").click()
    expect(stage.get_by_text("Sel=0", exact=True)).to_be_visible()

    # 4) #183 Thumbnail object-fit, inset border, remove fade/label, loading disabled
    run_source(
        page,
        """import { mount, View } from "nsh";
import { Thumbnail } from "astryx-nsh";
const IMG = "data:image/svg+xml;utf8,%3Csvg xmlns='http://www.w3.org/2000/svg' width='100' height='100'%3E%3Crect width='100' height='100' fill='%2338bdf8'/%3E%3C/svg%3E";
mount(() => (
  <View class="p-5 flex-row gap-4">
    <Thumbnail src={IMG} alt="Preview alt" label="Preview label" onClick={() => {}} onRemove={() => {}} />
    <Thumbnail src={IMG} alt="Uploading" label="Uploading label" isLoading onClick={() => {}} />
  </View>
));""",
    )
    stage = page.locator("#stage")
    img = stage.locator("img").first
    expect(img).to_be_visible()
    assert css(img, "objectFit") == "cover"
    open_btn = stage.get_by_role("button", name="Open Preview label: Preview alt")
    expect(open_btn).to_be_visible()
    assert css(open_btn, "cursor") == "pointer"
    remove_btn = stage.get_by_role("button", name="Remove Preview label: Preview alt")
    expect(remove_btn).to_be_visible()
    rbox = remove_btn.bounding_box()
    assert rbox and abs(rbox["width"] - 20) <= 1 and abs(rbox["height"] - 20) <= 1, rbox
    expect(remove_btn).to_have_css("border-top-left-radius", "6px")
    remove_icon_src = remove_btn.locator("img").first.get_attribute("src") or ""
    assert "#ffffff" in unquote(remove_icon_src).lower(), "remove button icon must be on-dark"
    assert css(remove_btn, "backgroundColor") in ("rgba(0, 0, 0, 0.5)", "rgba(0, 0, 0, 0.8)")
    slot = remove_btn.locator("..")
    assert "0.125s" in css(slot, "transitionDuration") or "0.175s" in css(slot, "transitionDuration")
    # Hover reveals remove and interactive overlay fades; before hover opacity 0.
    assert css(slot, "opacity") == "0" or float(css(slot, "opacity")) <= 0.05
    open_btn.hover()
    page.wait_for_timeout(220)
    assert float(css(slot, "opacity")) > 0.9
    loading_open = stage.get_by_role("button", name="Open Uploading label: Uploading")
    expect(loading_open).to_have_attribute("aria-disabled", "true")
    # Inset border ring on loaded image.
    inset = stage.evaluate(
        """() => Array.from(document.querySelectorAll('#stage div')).some(el => {
            const cs = getComputedStyle(el);
            return cs.borderTopWidth === '1px' && cs.pointerEvents === 'none';
        })"""
    )
    assert inset, "Thumbnail must render a 1px inset border ring"

    # 5) #126/#183 Timer zero padding, tabular nums, <time datetime>
    page.goto(urljoin(SITE_URL, "en/timer/"))
    wait_ready(page)
    stage = page.locator("#stage")
    times = stage.locator("time")
    assert times.count() >= 2, "Timer must render semantic <time> elements"
    timer_dt = times.first.get_attribute("datetime") or ""
    assert re.match(r"^PT[0-9]+S$", timer_dt), timer_dt
    timer_text = times.first.locator("span").first
    assert css(timer_text, "fontVariantNumeric") == "tabular-nums"
    expect(times.first).to_contain_text("1h 02m")
    assert css(times.first, "display") in ("inline", "block", "flex")

    # 6) #183 Timestamp color, link props, focusable hover card, dl typography, copy flip
    run_source(
        page,
        """import { mount, Text, View } from "nsh";
import { Timestamp } from "astryx-nsh";
mount(() => (
  <View class="p-5 flex-col gap-3">
    <Timestamp value="2026-03-25T12:00:00Z" format="relative" />
    <Timestamp value="2026-03-25T12:00:00Z" format="system_date_time" type="body" />
    <Timestamp value="2026-03-26T12:00:00Z" format="system_date_time" href="https://example.com/event" target="_blank" rel="noopener" />
    <Text>TS_READY</Text>
  </View>
));""",
    )
    stage = page.locator("#stage")
    expect(stage.get_by_text("TS_READY", exact=True)).to_be_visible()
    page.wait_for_timeout(160)
    times = stage.locator("time")
    assert times.count() >= 3
    expect(times.nth(1)).to_have_attribute("datetime", "2026-03-25T12:00:00.000Z")
    body_text = stage.get_by_text("2026-03-25 12:00:00", exact=True)
    assert css(body_text, "color") == "rgb(71, 71, 71)", css(body_text, "color")
    link = stage.locator("a[href='https://example.com/event']")
    expect(link).to_be_visible()
    expect(link).to_have_attribute("target", "_blank")
    assert "noopener" in (link.get_attribute("rel") or "")
    # Focus relative trigger -> hover card; default label column omitted.
    rel_time = times.first
    expect(rel_time).to_have_attribute("tabindex", "0")
    rel_time.evaluate(
        """el => {
            const probe = document.createElement('button');
            probe.id = 'focus-probe';
            probe.textContent = 'probe';
            el.parentElement.insertBefore(probe, el);
            probe.focus();
        }"""
    )
    page.keyboard.press("Tab")
    page.wait_for_timeout(350)
    assert page.evaluate("document.activeElement && document.activeElement.tagName") == "TIME"
    copy_btn = stage.locator("[role=button][aria-label^='Copy']").first
    expect(copy_btn).to_be_visible()
    assert css(copy_btn, "cursor") == "pointer"
    assert css(copy_btn, "backgroundColor") in ("rgba(0, 0, 0, 0)", "transparent")
    card_value = stage.locator("[role=dialog], [role=group]").filter(has_text="March 25, 2026")
    expect(card_value.first).to_be_visible()

    # Configured entries: aligned grid, 12/20 secondary labels, 14/20 primary values, copy flips icon.
    run_source(
        page,
        """import { mount, View } from "nsh";
import { Timestamp } from "astryx-nsh";
mount(() => (
  <View class="p-5">
    <Timestamp
      value="2026-03-27T12:00:00Z"
      format="system_date_time"
      tooltipEntries={[
        { label: "Local", timezoneID: "UTC", format: "system_date_time", isCopyable: true },
        { label: "ISO", timezoneID: "UTC", format: "system_date_time", isCopyable: true },
      ]}
    />
  </View>
));""",
    )
    stage = page.locator("#stage")
    page.wait_for_timeout(150)
    ts = stage.locator("time").first
    expect(ts).to_have_attribute("tabindex", "0")
    ts.evaluate(
        """el => {
            const probe = document.createElement('button');
            probe.id = 'focus-probe-2';
            probe.textContent = 'probe';
            el.parentElement.insertBefore(probe, el);
            probe.focus();
        }"""
    )
    page.keyboard.press("Tab")
    page.wait_for_timeout(350)
    assert page.evaluate("document.activeElement && document.activeElement.tagName") == "TIME"
    grid = stage.evaluate(
        """() => {
            const leaf = txt => Array.from(document.querySelectorAll('#stage *'))
                .filter(el => el.children.length === 0 && el.textContent === txt && !el.closest('time'))
                .map(el => el.getBoundingClientRect());
            const labs = [leaf('Local')[0], leaf('ISO')[0]];
            const vals = leaf('2026-03-27 12:00:00');
            const btns = Array.from(document.querySelectorAll('#stage [role=button]'))
                .map(el => el.getBoundingClientRect());
            const maxLabelRight = Math.max(labs[0].right, labs[1].right);
            return {
                labelAligned: Math.abs(labs[0].left - labs[1].left) <= 0.5,
                valueAligned: vals.length === 2 && Math.abs(vals[0].left - vals[1].left) <= 0.5,
                colGap: vals[0].left - maxLabelRight,
                rowGap: btns[1].top - btns[0].bottom,
            };
        }"""
    )
    assert grid["labelAligned"] and grid["valueAligned"], f"Timestamp hover card must align columns: {grid}"
    assert abs(grid["colGap"] - 16) <= 1.0, f"Timestamp hover card column gap must be 16px, got {grid['colGap']}"
    assert abs(grid["rowGap"] - 8) <= 1.0, f"Timestamp hover card row gap must be 8px, got {grid['rowGap']}"
    local_label = stage.get_by_text("Local", exact=True)
    expect(local_label).to_be_visible()
    assert_text_metrics(local_label, page, 12, 20, "Timestamp hover label")
    assert css(local_label, "color") == "rgb(71, 71, 71)"
    value = stage.get_by_text("2026-03-27 12:00:00", exact=True).last
    assert_text_metrics(value, page, 14, 20, "Timestamp hover value")
    copy_btn = stage.locator("[role=button][aria-label^='Copy']").first
    before_icon = copy_btn.locator("img").first.get_attribute("src") or ""
    copy_btn.click()
    page.wait_for_timeout(200)
    copied_btn = stage.locator("[role=button][aria-label='Copied']").first
    expect(copied_btn).to_be_visible()
    after_icon = copied_btn.locator("img").first.get_attribute("src") or ""
    assert before_icon != after_icon, "Copy icon must flip copy -> check"
    page.wait_for_timeout(1500)
    expect(stage.locator("[role=button][aria-label^='Copy']").first).to_be_visible()


    # Stage 1 adversarial regressions: Theme variant/drag, wordBreak/RTL/label, subpath Link,
    # reactive List/MetadataList, children Table, Timestamp tab-out, Item interactiveRef.
    run_source(
        page,
        """import { mount, View } from "nsh";
import { Heading, InternationalizationProvider, Text } from "astryx-nsh";
import { defineTheme, Theme } from "astryx-nsh/Theme";
import { Icon } from "astryx-nsh";
const theme = defineTheme({
  name: "probe",
  iconVariants: ["filled"],
  icons: {
    star: ({ variant }) => <Text>{"STAR:" + (variant ?? "NONE")}</Text>,
    drag: () => <Text>CUSTOM-DRAG</Text>,
  },
});
mount(() => (
  <View class="p-6 flex-col gap-3" style={{ width: 400 }}>
    <Theme theme={theme}><View style={{ width: 200 }}><Icon icon="star" variant="filled" /><Icon icon="drag" /></View></Theme>
    <View style={{ width: 60 }}><Text testID="wb-all" wordBreak="break-all">AAAABBBBCCCCDDDDEEEEFFFF</Text></View>
    <Text as="label">LabelText</Text>
    <InternationalizationProvider locale="ar-SA" dir="rtl">
      <View testID="rtl-box" style={{ width: 300 }}>
        <Heading testID="rtl-h-end" level={3} justify="end">HEndRTL</Heading>
      </View>
    </InternationalizationProvider>
  </View>
));""",
    )
    stage = page.locator("#stage")
    stage_text = stage.inner_text()
    assert "STAR:filled" in stage_text and "CUSTOM-DRAG" in stage_text, stage_text
    assert stage.locator("label").count() >= 1
    wb = stage.locator("[data-testid='wb-all']")
    assert css(wb, "wordBreak") == "break-all"
    assert css(wb, "overflowWrap") == "break-word"
    rtl = stage.evaluate(
        """() => {
            const box = document.querySelector('[data-testid="rtl-box"]').getBoundingClientRect();
            const span = document.querySelector('[data-testid="rtl-h-end"] span').getBoundingClientRect();
            return {left: span.left - box.left, right: box.right - span.right};
        }"""
    )
    assert rtl["left"] <= 1.5 and rtl["right"] > 50, rtl

    run_source(
        page,
        """import { mount, View } from "nsh";
import { Link } from "astryx-nsh/Link";
mount(() => (
  <View class="p-6 flex-col gap-3">
    <Link href="https://example.com" target="_blank" rel="noopener">ExternalSubpath</Link>
    <Link href="#x" isDisabled>DisabledSubpath</Link>
  </View>
));""",
    )
    stage = page.locator("#stage")
    ext = stage.locator("a").first
    expect(ext).to_have_attribute("target", "_blank")
    assert "noopener" in (ext.get_attribute("rel") or "")
    disabled = stage.locator("[role=link]").filter(has_text="DisabledSubpath").first
    expect(disabled).to_have_attribute("tabindex", "0")
    expect(disabled).to_have_attribute("aria-disabled", "true")

    run_source(
        page,
        """import { mount, signal, View } from "nsh";
import { Button, List, ListItem, Text } from "astryx-nsh";
mount(() => {
  const items = signal(["One", "Two", "Three"]);
  const style = signal("disc");
  return (
    <View class="p-5 flex-col gap-3">
      <View style={{ flexDirection: "row", gap: 8 }}>
        <Button label="RemoveFirst" onClick={() => items.set(["Two", "Three"])} />
        <Button label="ToDecimal" onClick={() => style.set("decimal")} />
      </View>
      <List listStyle={style()}><>{items().map((t) => <ListItem label={t} />)}</></List>
      <List listStyle="disc"><View><Text>PlainText</Text></View></List>
    </View>
  );
});""",
    )
    stage = page.locator("#stage")
    page.get_by_role("button", name="ToDecimal").click()
    page.wait_for_timeout(250)
    assert stage.get_by_text("1.", exact=True).count() == 1
    assert stage.get_by_text("2.", exact=True).count() == 1
    page.get_by_role("button", name="RemoveFirst").click()
    page.wait_for_timeout(250)
    assert stage.get_by_text("1.", exact=True).count() == 1
    assert stage.get_by_text("2.", exact=True).count() == 1
    plain_dot = stage.evaluate(
        """() => Array.from(document.querySelectorAll('#stage div')).some(el => {
            const r = el.getBoundingClientRect();
            return Math.abs(r.width - 6) < 0.6 && Math.abs(r.height - 6) < 0.6;
        })"""
    )
    assert plain_dot, "non-ListItem List children must keep their geometric marker"

    run_source(
        page,
        """import { mount, View } from "nsh";
import { MetadataList, MetadataListItem } from "astryx-nsh";
mount(() => (
  <View class="p-6 flex-col gap-4" style={{ width: 560 }}>
    <View testID="m1">
      <MetadataList columns={1}>
        <MetadataListItem label="A">Alpha</MetadataListItem>
        <MetadataListItem label="B">Beta</MetadataListItem>
      </MetadataList>
    </View>
    <View testID="m2">
      <MetadataList columns={2} label={{ position: "start" }}>
        <MetadataListItem label="C">Gamma</MetadataListItem>
        <MetadataListItem label="D">Delta</MetadataListItem>
        <MetadataListItem label="E">Epsilon</MetadataListItem>
      </MetadataList>
    </View>
  </View>
));""",
    )
    meta = page.evaluate(
        """() => {
            const leaf = (id, txt) => {
                const root = document.querySelector(`[data-testid="${id}"]`);
                const el = Array.from(root.querySelectorAll('span')).find((s) => s.textContent === txt);
                return el ? el.getBoundingClientRect() : null;
            };
            const a = leaf('m1', 'Alpha'), b = leaf('m1', 'Beta');
            const c = leaf('m2', 'Gamma'), e = leaf('m2', 'Epsilon');
            return {sameColumn: Math.abs(a.x - b.x) < 1 && b.y > a.y, twoColumns: e.y > c.y};
        }"""
    )
    assert meta["sameColumn"] and meta["twoColumns"], meta

    run_source(
        page,
        """import { mount, View } from "nsh";
import { Table, TableHeader, TableBody, TableRow, TableHeaderCell, TableCell } from "astryx-nsh";
mount(() => (
  <View class="p-5">
    <Table label="Kids" isStriped hasHover={false} dividers="grid">
      <TableHeader><TableRow isHeaderRow><TableHeaderCell>H1</TableHeaderCell><TableHeaderCell>H2</TableHeaderCell></TableRow></TableHeader>
      <TableBody>
        <TableRow><TableCell>R1C1</TableCell><TableCell>R1C2</TableCell></TableRow>
        <TableRow><TableCell>R2C1</TableCell><TableCell>R2C2</TableCell></TableRow>
      </TableBody>
    </Table>
  </View>
));""",
    )
    kids = page.evaluate(
        """() => {
            const rows = Array.from(document.querySelectorAll('#stage [role=row]'));
            const border = (cell, side) => {
                const bd = cell?.querySelector(':scope > .nsh-border');
                return bd ? getComputedStyle(bd)[side] : '0px';
            };
            const hdr0 = rows[0].querySelectorAll('[role=columnheader]')[0];
            const lastCells = rows[2].querySelectorAll('[role=cell]');
            return {
                evenBg: getComputedStyle(rows[2]).backgroundColor,
                lastBottom: border(lastCells[0], 'borderBottomWidth'),
                headerDivider: border(hdr0, 'borderRightWidth'),
                lastColDivider: border(lastCells[1], 'borderRightWidth'),
            };
        }"""
    )
    assert kids["evenBg"] == "rgb(241, 241, 241)", kids
    assert kids["lastBottom"] == "0px" and kids["headerDivider"] == "1px" and kids["lastColDivider"] == "0px", kids

    run_source(
        page,
        """import { mount, View } from "nsh";
import { Button, Timestamp } from "astryx-nsh";
mount(() => (
  <View class="p-5 flex-col gap-3">
    <Timestamp value="2026-03-25T12:00:00Z" format="relative" />
    <Button label="AfterTimestamp" onClick={() => {}} />
  </View>
));""",
    )
    stage = page.locator("#stage")
    rel_time = stage.locator("time").first
    rel_time.evaluate(
        """el => {
            const probe = document.createElement('button');
            probe.id = 'ts-probe';
            el.parentElement.insertBefore(probe, el);
            probe.focus();
        }"""
    )
    page.keyboard.press("Tab")
    page.wait_for_timeout(220)
    assert stage.locator("[role=group]").count() == 1
    page.keyboard.press("Tab")
    page.wait_for_timeout(100)
    assert stage.locator("[role=group]").count() == 1
    page.keyboard.press("Tab")
    page.wait_for_timeout(300)
    assert stage.locator("[role=group]").count() == 0
    stage.get_by_role("button", name="AfterTimestamp").click()

    run_source(
        page,
        """import { mount, View } from "nsh";
import { Item } from "astryx-nsh";
mount(() => (
  <View class="p-5"><Item label="Delegated" interactiveRef={{ current: null }} /></View>
));""",
    )
    row = page.locator("#stage [role=group]").first
    expect(row).not_to_have_attribute("tabindex", "0")
    assert css(row, "cursor") == "pointer"

    # Stage 3 adversarial regressions: live Timestamp, Item target/disabled,
    # mixed List rows + hasDividers, dynamic Table stripes/footer/RTL/Tree,
    # Text wordBreak reflow/label sibling order/Heading display=block.
    run_source(
        page,
        """import { mount, View } from "nsh";
import { Timestamp } from "astryx-nsh";
const started = new Date(Date.now() - 12000).toISOString();
mount(() => <View class="p-5"><Timestamp value={started} format="relative" isLive /></View>);""",
    )
    time_el = page.locator("#stage time").first
    t0 = time_el.inner_text()
    page.wait_for_timeout(2400)
    t1 = time_el.inner_text()
    assert t0 != t1, (t0, t1)

    run_source(
        page,
        """import { mount, signal, View } from "nsh";
import { Button, IconButton, Item, Switch, Text } from "astryx-nsh";
mount(() => {
  const log = signal("none");
  const singleSw = signal(false);
  const sw = signal(false);
  const lockedSw = signal(false);
  const singleRef = { current: null };
  const swRef = { current: null };
  const lockedRef = { current: null };
  return (
    <View class="p-5 flex-col gap-3" style={{ width: 480 }}>
      <Text testID="log">{`${log()}|single=${singleSw()}|sw=${sw()}|locked=${lockedSw()}`}</Text>
      <View testID="item-single">
        <Item
          label="Single switch row"
          endContent={<Switch ref={(el) => { singleRef.current = el; }} value={singleSw()} isLabelHidden label="Toggle single" onChange={() => { singleSw.set(!singleSw()); log.set("single-sw"); }} />}
          interactiveRef={singleRef}
        />
      </View>
      <View testID="item-multi">
        <Item
          label="Enable notifications"
          startContent={<IconButton icon="info" label="More info" onClick={() => log.set("info-btn")} />}
          endContent={<Button ref={(el) => { swRef.current = el; }} label="TargetAction" onClick={() => { sw.set(true); log.set("target-btn"); }} />}
          interactiveRef={swRef}
        />
      </View>
      <View testID="item-disabled">
        <Item
          isDisabled
          label="Locked row"
          endContent={<Button ref={(el) => { lockedRef.current = el; }} label="LockedBtn" onClick={() => { lockedSw.set(true); log.set("locked-fired"); }} />}
          interactiveRef={lockedRef}
        />
      </View>
    </View>
  );
});""",
    )
    page.locator("[data-testid='item-single']").get_by_text("Single switch row", exact=True).first.click()
    page.wait_for_timeout(120)
    assert "single=true" in page.locator("[data-testid='log']").inner_text()
    page.locator("[data-testid='item-multi']").get_by_text("Enable notifications", exact=True).first.click()
    page.wait_for_timeout(120)
    multi_log = page.locator("[data-testid='log']").inner_text()
    assert "target-btn|single=true|sw=true|locked=false" in multi_log, multi_log
    page.locator("[data-testid='item-disabled']").get_by_text("Locked row", exact=True).first.click(force=True)
    page.wait_for_timeout(120)
    assert "locked=false" in page.locator("[data-testid='log']").inner_text()

    run_source(
        page,
        """import { mount, View } from "nsh";
import { List, ListItem, Text } from "astryx-nsh";
mount(() => (
  <View class="p-5 flex-col gap-4" style={{ width: 420 }}>
    <View testID="mixed-list">
      <List listStyle="decimal">
        <View><Text>PlainFirst</Text></View>
        <ListItem label="ItemSecond" />
      </List>
    </View>
    <View testID="compact-dividers">
      <List density="compact" hasDividers>
        <ListItem label="CompactRow1" onClick={() => {}} />
        <ListItem label="CompactRow2" onClick={() => {}} />
      </List>
    </View>
  </View>
));""",
    )
    mixed = page.evaluate(
        """() => Array.from(document.querySelectorAll('[data-testid="mixed-list"] li')).map(li => li.innerText.trim())"""
    )
    normalized_mixed = [" ".join(item.split()) for item in mixed]
    assert normalized_mixed[0].startswith("1. PlainFirst"), mixed
    assert normalized_mixed[1].startswith("2. ItemSecond"), mixed
    compact_radius = page.evaluate(
        """() => getComputedStyle(document.querySelector('[data-testid="compact-dividers"] [role="button"]')).borderTopLeftRadius"""
    )
    assert compact_radius == "0px", compact_radius

    run_source(
        page,
        """import { mount, signal, View } from "nsh";
import { Button, InternationalizationProvider, Table, TableHeader, TableBody, TableFooter, TableRow, TableHeaderCell, TableCell, TreeList } from "astryx-nsh";
mount(() => {
  const rows = signal(["RowA", "RowB", "RowC"]);
  return (
    <View class="p-5 flex-col gap-4" style={{ width: 520 }}>
      <Button label="DropFirstRow" onClick={() => rows.set(["RowB", "RowC"])} />
      <View testID="dyn-striped">
        <Table label="DynStriped" isStriped dividers="rows">
          <TableHeader><TableRow isHeaderRow><TableHeaderCell>Col</TableHeaderCell></TableRow></TableHeader>
          <TableBody>{rows().map((r) => <TableRow><TableCell>{r}</TableCell></TableRow>)}</TableBody>
          <TableFooter><TableRow><TableCell>FooterTotal</TableCell></TableRow></TableFooter>
        </Table>
      </View>
      <InternationalizationProvider locale="ar-SA" dir="rtl">
        <View testID="rtl-table">
          <Table label="RtlTable" dividers="grid">
            <TableHeader><TableRow isHeaderRow><TableHeaderCell>H1</TableHeaderCell><TableHeaderCell>H2</TableHeaderCell></TableRow></TableHeader>
            <TableBody><TableRow><TableCell>C1</TableCell><TableCell>C2</TableCell></TableRow></TableBody>
          </Table>
        </View>
        <View testID="rtl-tree" style={{ width: 320 }}>
          <TreeList accessibilityLabel="RtlTree" variant="lineGuides" items={[{ id: "p1", label: "Parent", isExpanded: true, children: [{ id: "c1", label: "Child" }] }]} />
        </View>
      </InternationalizationProvider>
    </View>
  );
});""",
    )
    table_colors = page.evaluate(
        """() => {
            const root = document.querySelector('[data-testid="dyn-striped"]');
            const rows = Array.from(root.querySelectorAll('[role="rowgroup"]')[1].querySelectorAll('[role="row"]'));
            const lastBorder = rows[rows.length - 1].querySelector('[role="cell"] > .nsh-border');
            return {
                bg: rows.map(r => getComputedStyle(r).backgroundColor),
                border: lastBorder ? getComputedStyle(lastBorder).borderBottomWidth : null,
            };
        }"""
    )
    assert table_colors["bg"] == ["rgba(0, 0, 0, 0)", "rgb(241, 241, 241)", "rgba(0, 0, 0, 0)"], table_colors
    assert table_colors["border"] == "1px", table_colors
    page.get_by_role("button", name="DropFirstRow").click()
    page.wait_for_timeout(180)
    after_colors = page.evaluate(
        """() => Array.from(document.querySelector('[data-testid="dyn-striped"]').querySelectorAll('[role="rowgroup"]')[1].querySelectorAll('[role="row"]')).map(r => getComputedStyle(r).backgroundColor)"""
    )
    assert after_colors == ["rgba(0, 0, 0, 0)", "rgb(241, 241, 241)"], after_colors
    rtl_info = page.evaluate(
        """() => {
            const tbl = document.querySelector('[data-testid="rtl-table"]');
            const cells = Array.from(tbl.querySelectorAll('[role="cell"]')).map(c => {
                const box = c.getBoundingClientRect();
                const border = c.querySelector(':scope > .nsh-border');
                return { text: c.innerText.trim(), left: Math.round(box.left), borderL: border ? getComputedStyle(border).borderLeftWidth : '0px' };
            });
            const tree = document.querySelector('[data-testid="rtl-tree"]');
            const treeBox = tree.getBoundingClientRect();
            const item = tree.querySelector('[role="treeitem"]');
            const span = item.querySelector('span');
            const img = item.querySelector('img');
            const guides = Array.from(item.querySelectorAll('div')).filter(d => Math.abs(d.getBoundingClientRect().width - 1) < 0.2 && d.getBoundingClientRect().height > 10);
            return {
                c1: cells.find(c => c.text === 'C1'), c2: cells.find(c => c.text === 'C2'),
                textLeft: Math.round(span.getBoundingClientRect().left - treeBox.left),
                iconLeft: Math.round(img.getBoundingClientRect().left - treeBox.left),
                guides: guides.map(g => Math.round(g.getBoundingClientRect().left - treeBox.left)),
            };
        }"""
    )
    assert rtl_info["c1"]["left"] > rtl_info["c2"]["left"] and rtl_info["c1"]["borderL"] == "1px", rtl_info
    assert rtl_info["c2"]["borderL"] == "0px", rtl_info
    assert rtl_info["textLeft"] > 200 and rtl_info["iconLeft"] > 250 and all(g > 250 for g in rtl_info["guides"]), rtl_info

    run_source(
        page,
        """import { mount, signal, View } from "nsh";
import { Button, Heading, Text } from "astryx-nsh";
mount(() => {
  const wb = signal<"break-word" | "break-all">("break-word");
  const prepend = signal(false);
  const show = signal(true);
  return (
    <View class="p-5 flex-col gap-3">
      <Button label="SwitchWB" onClick={() => wb.set("break-all")} />
      <Button label="PrependBtn" onClick={() => prepend.set(true)} />
      <Button label="ToggleLabel" onClick={() => show.set(!show())} />
      <View testID="wb-layout" style={{ width: 140 }}>
        <Text testID="wb-static-all" wordBreak="break-all">HelloWorld AAAABBBBCCCC</Text>
      </View>
      <View style={{ width: 140 }}>
        <Text testID="wb-reactive" wordBreak={wb()}>AAAABBBBCCCCDDDDEEEE</Text>
      </View>
      <View testID="sibling-order">
        {prepend() ? <Button label="FirstButton" onClick={() => {}} /> : null}
        <Text as="label">SecondLabel</Text>
      </View>
      <View testID="toggle-label-box">{show() ? <Text as="label">StaticToggleLabel</Text> : null}</View>
      <View style={{ width: 300, alignItems: "center" }}>
        <Heading testID="h-explicit-block" level={3} display="block">ExplicitBlockHeading</Heading>
      </View>
    </View>
  );
});""",
    )
    wb_info = page.evaluate(
        """() => {
            const box = document.querySelector('[data-testid="wb-layout"]');
            const runs = Array.from(box.querySelectorAll('.nsh-run')).map(r => ({ text: r.textContent, top: Math.round(r.getBoundingClientRect().top - box.getBoundingClientRect().top) }));
            const heading = document.querySelector('[data-testid="h-explicit-block"]');
            const labelBox = document.querySelector('[data-testid="toggle-label-box"]');
            return { runs, headingWidth: Math.round(heading.getBoundingClientRect().width), labels: labelBox.querySelectorAll('label').length };
        }"""
    )
    assert wb_info["runs"] and wb_info["runs"][0]["text"].startswith("HelloWorld A"), wb_info
    assert wb_info["headingWidth"] == 300, wb_info
    assert wb_info["labels"] == 1, wb_info
    page.get_by_role("button", name="SwitchWB").click()
    page.get_by_role("button", name="PrependBtn").click()
    page.get_by_role("button", name="ToggleLabel").click()
    page.wait_for_timeout(180)
    text_after = page.evaluate(
        """() => {
            const reactive = document.querySelector('[data-testid="wb-reactive"]');
            const sibling = document.querySelector('[data-testid="sibling-order"]');
            return {
                wordBreak: getComputedStyle(reactive).wordBreak,
                order: Array.from(sibling.children).map(c => c.innerText.trim()),
                labels: document.querySelector('[data-testid="toggle-label-box"]').querySelectorAll('label').length,
            };
        }"""
    )
    assert text_after["wordBreak"] == "break-all", text_after
    assert text_after["order"] == ["FirstButton", "SecondLabel"], text_after
    assert text_after["labels"] == 0, text_after

    browser.close()

print("Wave 5-A Chromium E2E passed.")
