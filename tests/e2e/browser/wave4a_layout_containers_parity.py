"""Playwright Chromium E2E regressions for Wave 4-A (#106, #113 AppShell, #117, #169, #170, #171, #172)."""

import os
from urllib.parse import urljoin

from playwright.sync_api import expect, sync_playwright

SITE_URL = os.environ.get("SITE_URL", "http://127.0.0.1:4173/").rstrip("/") + "/"


def wait_ready(page) -> None:
    page.wait_for_selector("#status[data-state='ready']", timeout=30000)


def set_mode(page, mode: str) -> None:
    page.evaluate(
        f"document.documentElement.dataset.mode = '{mode}';"
        "window.dispatchEvent(new Event('astryx-appearance-change'));"
    )
    page.wait_for_timeout(120)


def has_nonzero_transition(locator) -> bool:
    return bool(
        locator.evaluate(
            """el => {
                const nodes = [el, ...el.querySelectorAll('*')];
                return nodes.some(n => {
                    const dur = getComputedStyle(n).transitionDuration || '0s';
                    return dur.split(',').some(d => parseFloat(d) > 0);
                });
            }"""
        )
    )


def run_source(page, code: str) -> None:
    if page.url.rstrip("/").endswith("/en/playground"):
        page.goto("about:blank")
    page.goto(urljoin(SITE_URL, "en/playground/"), wait_until="load", timeout=30000)
    source = page.locator("#source")
    expect(source).to_be_visible(timeout=30000)
    source.fill(code)
    page.locator("#run").click()
    wait_ready(page)
    page.wait_for_timeout(150)


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.environ.get("CHROMIUM") or None)
    page = browser.new_page(viewport={"width": 1280, "height": 900})
    stage = page.locator("#stage")

    # 1) #113 (AppShell part) & #169: Opaque wash background (#f1f1f1 / #1b1b1b),
    # 28px elevated corner radius, skip link pointer/styling, and transitions.
    page.goto(urljoin(SITE_URL, "en/app-shell/"))
    wait_ready(page)
    set_mode(page, "light")
    skip_link = stage.locator('[role="link"][aria-label="Skip to main content"]').first
    expect(skip_link).to_be_attached()
    assert skip_link.evaluate("el => getComputedStyle(el).cursor") == "pointer"

    light_wash_ok = stage.evaluate(
        """el => Array.from(el.querySelectorAll('div')).some(
            d => getComputedStyle(d).backgroundColor === 'rgb(241, 241, 241)'
        )"""
    )
    assert light_wash_ok, "AppShell light wash background must be opaque rgb(241, 241, 241)"

    run_source(
        page,
        """import { mount, View } from "nsh";
import { AppShell, SideNav, SideNavItem, Text, TopNav } from "astryx-nsh";
mount(() => (
  <View class="h-full w-full">
    <AppShell
      variant="elevated"
      mobileNav={{ breakpoint: "none" }}
      topNav={<TopNav><Text>Top Bar</Text></TopNav>}
      sideNav={<SideNav><SideNavItem label="Home" isSelected /></SideNav>}
    >
      <Text>Elevated Main</Text>
    </AppShell>
  </View>
));""",
    )
    has_28_radius = stage.evaluate(
        """el => Array.from(el.querySelectorAll('div')).some(d => {
            const cs = getComputedStyle(d);
            return cs.borderTopLeftRadius === '28px' || cs.borderStartStartRadius === '28px';
        })"""
    )
    assert has_28_radius, "AppShell elevated variant must use 28px (--radius-page) top-start radius"
    assert has_nonzero_transition(stage), "AppShell should declare non-zero collapse/glide transitions"

    set_mode(page, "dark")
    dark_wash_ok = stage.evaluate(
        """el => Array.from(el.querySelectorAll('div')).some(
            d => getComputedStyle(d).backgroundColor === 'rgb(27, 27, 27)'
        )"""
    )
    assert dark_wash_ok, "AppShell dark wash background must be opaque rgb(27, 27, 27)"
    set_mode(page, "light")

    # 2) #170: ClickableCard & SelectableCard hover/press transitions, no outer button/checkbox
    # wrapping children, chromatic selected border, disabled tab stop, fixed-height scroll.
    page.goto(urljoin(SITE_URL, "en/clickable-card/"))
    wait_ready(page)
    assert has_nonzero_transition(stage), "ClickableCard must declare non-zero CSS transitions"
    run_source(
        page,
        """import { mount, signal, View } from "nsh";
import { Button, ClickableCard, SelectableCard, Text, VStack } from "astryx-nsh";
mount(() => {
  const outerClicks = signal(0);
  const innerClicks = signal(0);
  const sel = signal(true);
  return (
    <View class="p-4">
      <VStack gap={3}>
        <ClickableCard
          label="Project card"
          height={90}
          onClick={() => outerClicks.set(outerClicks() + 1)}
        >
          <VStack gap={2}>
            <Text>{`Outer=${outerClicks()} Inner=${innerClicks()}`}</Text>
            <Button label="Nested Action" onClick={() => innerClicks.set(innerClicks() + 1)} />
            <Text>Line 2</Text>
            <Text>Line 3</Text>
            <Text>Line 4</Text>
          </VStack>
        </ClickableCard>
        <SelectableCard
          label="Blue option"
          variant="blue"
          isSelected={sel()}
          onChange={(v) => sel.set(v)}
        >
          <Text>Blue option body</Text>
        </SelectableCard>
        <SelectableCard label="Disabled option" isDisabled isSelected={false} onChange={() => {}}>
          <Text>Locked body</Text>
        </SelectableCard>
      </VStack>
    </View>
  );
});""",
    )
    nested_btn = stage.get_by_role("button", name="Nested Action")
    expect(nested_btn).to_be_visible()
    # Verify NO ancestor of Nested Action has role="button" (no nested-interactive violation).
    has_button_ancestor = nested_btn.evaluate(
        "el => Boolean(el.parentElement && el.parentElement.closest('[role=\"button\"], [role=\"link\"], [role=\"checkbox\"]'))"
    )
    assert not has_button_ancestor, "ClickableCard must not wrap children in role=button/link"

    nested_btn.click()
    expect(stage).to_contain_text("Outer=0 Inner=1")
    stage.get_by_text("Outer=0 Inner=1").click()
    expect(stage).to_contain_text("Outer=1 Inner=1")

    # Disabled SelectableCard retains tabIndex="0".
    disabled_cb = stage.locator('[role="checkbox"][aria-label="Disabled option"]')
    expect(disabled_cb).to_have_attribute("tabindex", "0")

    # Selected blue SelectableCard renders chromatic blue border/ring, not neutral accent.
    set_mode(page, "light")
    blue_border = stage.evaluate(
        """el => Array.from(el.querySelectorAll('div')).some(d => {
            const cs = getComputedStyle(d);
            return cs.borderTopColor === 'rgb(161, 202, 255)'
                || (cs.boxShadow || '').includes('rgb(161, 202, 255)');
        })"""
    )
    assert blue_border, "Selected blue SelectableCard must use blue border token rgb(161, 202, 255)"

    # 3) #171: AspectRatio real images with fit="cover" and shape="ellipse" 50% radius.
    page.goto(urljoin(SITE_URL, "en/aspect-ratio/"))
    wait_ready(page)
    imgs = stage.locator("img")
    assert imgs.count() >= 3, f"AspectRatio example must render real <img> elements, got {imgs.count()}"
    first_img_box = imgs.first.bounding_box()
    assert first_img_box is not None and first_img_box["width"] >= 115 and first_img_box["height"] >= 115
    run_source(
        page,
        """import { Image, mount, View } from "nsh";
import { AspectRatio } from "astryx-nsh";
const IMG = "data:image/svg+xml;utf8,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 200 100'%3E%3Crect width='200' height='100' fill='%2338bdf8'/%3E%3C/svg%3E";
mount(() => (
  <View class="p-4" style={{ width: 220 }}>
    <AspectRatio ratio={2} shape="ellipse" fit="cover">
      <Image src={IMG} accessibilityLabel="Oval photo" />
    </AspectRatio>
  </View>
));""",
    )
    oval_img = stage.locator("img").first.bounding_box()
    assert oval_img is not None and oval_img["width"] >= 180 and oval_img["height"] >= 90, (
        f"AspectRatio fit='cover' must stretch <img> to fill 2:1 box, got {oval_img}"
    )
    has_ellipse_radius = stage.evaluate(
        """el => Array.from(el.querySelectorAll('div')).some(
            d => parseFloat(getComputedStyle(d).borderTopLeftRadius) >= 50
        )"""
    )
    assert has_ellipse_radius, "AspectRatio shape='ellipse' must apply rounded ellipse clip"

    # 4) #117 & #171: Carousel floating overlay buttons, slide groups, hasSnap, hasEdgeFade.
    page.goto(urljoin(SITE_URL, "en/carousel/"))
    wait_ready(page)
    assert stage.locator('[role="group"][aria-label^="Slide 1 of"]').count() >= 1
    run_source(
        page,
        """import { mount, View } from "nsh";
import { Card, Carousel, Text } from "astryx-nsh";
mount(() => (
  <View class="p-4" style={{ width: 380 }}>
    <Carousel gap={2} hasSnap hasEdgeFade hasButtons label="Snap carousel">
      {[1, 2, 3, 4, 5].map((n) => (
        <Card width={160} padding={3}><Text>{`Card ${n}`}</Text></Card>
      ))}
    </Carousel>
  </View>
));""",
    )
    snap_type = stage.evaluate(
        """el => {
            const scroller = el.querySelector('[role="group"][aria-label="Snap carousel"]');
            return scroller ? getComputedStyle(scroller).scrollSnapType : '';
        }"""
    )
    assert "x" in snap_type and "mandatory" in snap_type, (
        f"Carousel hasSnap must set scroll-snap-type: x mandatory, got {snap_type!r}"
    )
    assert has_nonzero_transition(stage), "Carousel floating pills/fades must have CSS transitions"

    # 5) #171: OverflowList hidden measurement copy does not leave a duplicate interactive element.
    page.goto(urljoin(SITE_URL, "en/overflow-list/"))
    wait_ready(page)
    page.wait_for_timeout(200)
    visible_buttons = stage.locator('[role="button"]').count()
    assert visible_buttons <= 5, (
        f"OverflowList must not leave duplicate measurement button in DOM (got {visible_buttons} buttons)"
    )

    # 6) #106 & #172: ResizeHandle canonical useResizable (resizable={sidebar}), pointer drag,
    # Enter collapse/expand restoring lastExpandedSize (280px!), perpendicular aria-orientation,
    # plus Layout Web Tab order (Start -> Content -> End) and end-slot ResizeHandle drag!
    page.goto(urljoin(SITE_URL, "en/resize-handle/"))
    wait_ready(page)
    handle = stage.locator('[aria-label="Resize sidebar"]').first
    expect(handle).to_be_visible()
    expect(handle).to_have_attribute("aria-orientation", "vertical")
    expect(stage).to_contain_text("200px wide")
    assert has_nonzero_transition(stage), "ResizeHandle divider/pill must declare CSS transitions"

    box = handle.bounding_box()
    assert box is not None
    cx = box["x"] + box["width"] / 2
    cy = box["y"] + box["height"] / 2
    page.mouse.move(cx, cy)
    page.mouse.down()
    page.mouse.move(cx + 80, cy, steps=8)
    page.mouse.up()
    page.wait_for_timeout(120)
    expect(stage).to_contain_text("280px wide")

    # Enter collapses -> sidebar concealed & aria-valuetext="Collapsed"; Enter again expands and restores 280px!
    handle.focus()
    page.keyboard.press("Enter")
    expect(stage).not_to_contain_text("280px wide")
    expect(handle).to_have_attribute("aria-valuetext", "Collapsed")
    page.keyboard.press("Enter")
    expect(stage).to_contain_text("280px wide")

    # Keyboard ArrowRight also updates width cleanly.
    page.keyboard.press("ArrowRight")
    expect(stage).to_contain_text("290px wide")

    # Verify Layout Web Tab order is Start -> Content -> End AND end-slot ResizeHandle drags cleanly!
    run_source(
        page,
        """import { mount, View } from "nsh";
import {
  Button, Card, Layout, LayoutContent, LayoutPanel, ResizeHandle, Text, useResizable, VStack,
} from "astryx-nsh";
mount(() => {
  const inspector = useResizable({ defaultSize: 160, minSize: 100, maxSize: 280 });
  return (
    <View class="p-4">
      <Card height={220} width={520}>
        <Layout
          height="fill"
          start={
            <LayoutPanel width={120}>
              <Button label="Start Btn" onClick={() => {}} />
            </LayoutPanel>
          }
          content={
            <LayoutContent isScrollable={false}>
              <Button label="Content Btn" onClick={() => {}} />
            </LayoutContent>
          }
          end={
            <>
              <ResizeHandle
                direction="horizontal"
                hasDivider
                isReversed
                resizable={inspector}
                label="Resize inspector"
              />
              <LayoutPanel resizable={inspector} hasDivider={false}>
                <VStack gap={1}>
                  <Text>{`End:${Math.round(inspector.size)}`}</Text>
                  <Button label="End Btn" onClick={() => {}} />
                </VStack>
              </LayoutPanel>
            </>
          }
        />
      </Card>
    </View>
  );
});""",
    )
    expect(stage).to_contain_text("End:160")
    start_btn = stage.get_by_role("button", name="Start Btn")
    content_btn = stage.get_by_role("button", name="Content Btn")
    end_grip = stage.locator('[aria-label="Resize inspector"]').first
    end_btn = stage.get_by_role("button", name="End Btn")
    start_btn.focus()
    page.keyboard.press("Tab")
    expect(content_btn).to_be_focused()
    page.keyboard.press("Tab")
    expect(end_grip).to_be_focused()
    page.keyboard.press("Tab")
    expect(end_btn).to_be_focused()

    # Drag end-slot ResizeHandle left by 40px -> isReversed grows inspector 160 -> 200!
    ebox = end_grip.bounding_box()
    assert ebox is not None
    ex = ebox["x"] + ebox["width"] / 2
    ey = ebox["y"] + ebox["height"] / 2
    page.mouse.move(ex, ey)
    page.mouse.down()
    page.mouse.move(ex - 40, ey, steps=6)
    page.mouse.up()
    page.wait_for_timeout(120)
    expect(stage).to_contain_text("End:200")

    # 7) #172: ScrollableArea axis="both", overscroll="contain", stickyContainment="always".
    page.goto(urljoin(SITE_URL, "en/scrollable-area/"))
    wait_ready(page)
    run_source(
        page,
        """import { mount, View } from "nsh";
import { ScrollableArea, Text } from "astryx-nsh";
mount(() => (
  <View class="p-4">
    <ScrollableArea
      label="2D grid"
      axis="both"
      overscroll="contain"
      stickyContainment="always"
      width={200}
      height={120}
    >
      <View style={{ width: 420, height: 320 }}>
        <Text>Matrix content</Text>
      </View>
    </ScrollableArea>
  </View>
));""",
    )
    vp = stage.get_by_role("group", name="2D grid")
    expect(vp).to_have_attribute("tabindex", "0")
    expect(stage).to_contain_text("Matrix content")

    # 8) Stage 3 regressions: useResizable percent+pixel types, multi-region overload,
    #    autoSaveId size:0 restore, keyboard ArrowLeft collapse at 50->40<=40, and AppShell
    #    skip_visual_overlay floating above sticky header in height="auto".
    run_source(
        page,
        """import { mount, View } from "nsh";
import {
  AppShell,
  Card,
  Layout,
  LayoutContent,
  LayoutPanel,
  ResizeHandle,
  Text,
  TopNav,
  percent,
  pixel,
  useResizable,
} from "astryx-nsh";
mount(() => {
  (globalThis as any).localStorage?.setItem(
    "astryx-resizable:stage3-zero",
    JSON.stringify({ size: 0, isCollapsed: true }),
  );
  const multi = useResizable({
    regions: {
      left: { defaultSize: percent(25, { min: pixel(180) }), minSize: pixel(120) },
      right: { defaultSize: 220 },
    },
  });
  const persisted = useResizable({
    defaultSize: 240,
    collapsible: true,
    autoSaveId: "stage3-zero",
  });
  const initCollapsed = persisted.isCollapsed;
  persisted.expand();
  const restored = Math.round(persisted.size);
  const kb = useResizable({ defaultSize: 60, collapsible: true });
  return (
    <View class="p-4" style={{ gap: 12 }}>
      <Text>{`MULTI=${Math.round(multi.left.size)},${Math.round(multi.right.size)} ZERO=${initCollapsed}:${restored} KB=${kb.isCollapsed}:${Math.round(kb.size)}`}</Text>
      <View style={{ width: 820, height: 100, overflow: "hidden" }}>
        <AppShell height="auto" topNav={<TopNav><Text>Sticky Header</Text></TopNav>}>
          <Text>Auto body</Text>
        </AppShell>
      </View>
      <Card height={120} width={420}>
        <Layout
          height="fill"
          start={
            <>
              <LayoutPanel resizable={kb}>
                <Text>KB Side</Text>
              </LayoutPanel>
              <ResizeHandle direction="horizontal" hasDivider resizable={kb} label="KB Handle" />
            </>
          }
          content={<LayoutContent isScrollable={false}><Text>KB Main</Text></LayoutContent>}
        />
      </Card>
    </View>
  );
});""",
    )
    expect(stage).to_contain_text("ZERO=true:240 KB=false:60")
    expect(stage).to_contain_text(",220 ")

    # Tab from #source into height="auto" AppShell skip link -> visual mirror pill floats above sticky header!
    page.locator("#source").focus()
    page.keyboard.press("Tab")
    expect(stage.locator('[aria-hidden="true"]', has_text="Skip to main content").first).to_be_visible()
    top_hit = page.evaluate(
        """() => {
          const matches = Array.from(document.querySelectorAll('#stage [aria-hidden="true"]'))
            .filter(n => (n.textContent || '').includes('Skip to main content'));
          if (!matches.length) return { found: false, width: 0, hitText: '' };
          const r = matches[matches.length - 1].getBoundingClientRect();
          const hit = document.elementFromPoint(r.left + r.width / 2, r.top + r.height / 2);
          return { found: true, width: r.width, hitText: hit ? (hit.textContent || '') : '' };
        }"""
    )
    assert top_hit["found"] and top_hit["width"] > 40 and "Skip to main content" in top_hit["hitText"], (
        f"AppShell skip visual overlay must be visible and topmost above sticky header, got {top_hit}"
    )

    # Keyboard ArrowLeft twice at default minSize=50, collapsedSize=40: 60 -> 50 -> 40 <= 40 collapses!
    kb_handle = stage.locator('[aria-label="KB Handle"]').first
    kb_handle.focus()
    page.keyboard.press("ArrowLeft")
    expect(stage).to_contain_text("KB=false:50")
    page.keyboard.press("ArrowLeft")
    expect(stage).to_contain_text("KB=true:0")

    print("Wave 4-A Playwright browser parity verification PASSED!")
    browser.close()
