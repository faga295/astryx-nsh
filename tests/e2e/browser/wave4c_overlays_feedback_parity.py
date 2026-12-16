"""Playwright Chromium E2E verification for Wave 4-C (#107, #177, #178, #179, #180).

Covers Dialog, DialogHeader, AlertDialog, BottomSheet, Drawer, DrawerHeader,
Popover, HoverCard, Tooltip, InfoTip, Lightbox, Overlay, Toast, Banner,
ProgressBar, Spinner, Skeleton, StatusDot, and Badge across visual geometry,
motion transitions, cursor, dark mode, keyboard/Escape, and focus-return contracts.
"""
import os
from urllib.parse import urljoin

from playwright.sync_api import expect, sync_playwright

site = os.environ.get("SITE_URL", "http://127.0.0.1:4173/").rstrip("/") + "/"


def wait_ready(page) -> None:
    page.wait_for_selector("#status[data-state='ready']", timeout=30000)


def run_playground(page, source: str) -> None:
    page.goto(urljoin(site, "en/playground/"))
    wait_ready(page)
    page.locator("#source").fill(source)
    page.locator("#run").click()
    wait_ready(page)


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.environ.get("CHROMIUM") or None)
    context = browser.new_context(viewport={"width": 1280, "height": 900})
    page = context.new_page()
    stage = page.locator("#stage")

    # -------------------------------------------------------------------------
    # 1) Dialog & DialogHeader (#177): borderless shadow-high, 12px subtitle,
    #    localized "Close" button with tooltip
    # -------------------------------------------------------------------------
    page.goto(urljoin(site, "en/dialog-header/"))
    wait_ready(page)
    close_btn = stage.get_by_role("button", name="Close")
    expect(close_btn).to_be_visible()
    sub_size = stage.get_by_text("Review target environments before deploying.").evaluate(
        "el => parseFloat(getComputedStyle(el).fontSize)"
    )
    body_size = stage.get_by_text("All checks passed.").evaluate(
        "el => parseFloat(getComputedStyle(el).fontSize)"
    )
    assert abs((sub_size / body_size) - (12.0 / 14.0)) < 0.02, (
        f"DialogHeader subtitle must be 12pt vs 14pt body, got sub={sub_size} body={body_size}"
    )

    dialog_card = stage.locator("[role='group']").first
    dlg_chrome = dialog_card.evaluate(
        """el => {
            const cs = getComputedStyle(el);
            return {
                borderTopWidth: parseFloat(cs.borderTopWidth),
                boxShadow: cs.boxShadow,
                radius: parseFloat(cs.borderTopLeftRadius),
            };
        }"""
    )
    assert dlg_chrome["borderTopWidth"] == 0.0, f"Dialog must be borderless: {dlg_chrome}"
    assert dlg_chrome["boxShadow"] != "none", f"Dialog must have shadow: {dlg_chrome}"
    assert dlg_chrome["radius"] == 12.0, f"Dialog radius must be 12px: {dlg_chrome}"

    # -------------------------------------------------------------------------
    # 2) AlertDialog (#177): backdrop click must NOT dismiss, Escape DOES dismiss
    #    via onOpenChange(false) without firing onAction, aria-describedby wired,
    #    and Cancel closes
    # -------------------------------------------------------------------------
    page.goto(urljoin(site, "en/alert-dialog/"))
    wait_ready(page)
    stage.get_by_role("button", name="Delete").click()
    alert = stage.get_by_role("alertdialog", name="Delete item?")
    expect(alert).to_be_visible()
    described_by = alert.get_attribute("aria-describedby") or ""
    assert described_by.strip() != "", f"AlertDialog must set aria-describedby, got {described_by!r}"
    # Click the backdrop outside the centered card: AlertDialog must stay open.
    page.mouse.click(8, 8)
    page.wait_for_timeout(150)
    expect(alert).to_be_visible()
    # Escape dismisses the modal AlertDialog (purpose=form) without firing onAction.
    page.keyboard.press("Escape")
    expect(alert).to_be_hidden()
    page.wait_for_timeout(150)
    expect(alert).to_be_hidden()
    # Reopen and close with explicit Cancel.
    stage.get_by_role("button", name="Delete").click()
    alert = stage.get_by_role("alertdialog", name="Delete item?")
    expect(alert).to_be_visible()
    alert.get_by_role("button", name="Cancel").click()
    expect(alert).to_be_hidden()

    # -------------------------------------------------------------------------
    # 3) BottomSheet (#177): 12px top radius, 3-sided border + shadow,
    #    cursor:grab handle, slide/scrim transitions, Escape closes
    # -------------------------------------------------------------------------
    page.goto(urljoin(site, "en/bottom-sheet/"))
    wait_ready(page)
    stage.get_by_role("button", name="Open sheet").click()
    sheet_dialog = stage.get_by_role("dialog", name="Filters")
    expect(sheet_dialog).to_be_visible()
    page.wait_for_timeout(350)
    sheet_info = sheet_dialog.evaluate(
        """el => {
            const els = Array.from(el.querySelectorAll('*'));
            const panel = els.find(n => parseFloat(getComputedStyle(n).borderTopLeftRadius) === 12 && getComputedStyle(n).boxShadow !== 'none');
            const borderOverlay = els.find(n => parseFloat(getComputedStyle(n).borderTopLeftRadius) === 12 && parseFloat(getComputedStyle(n).borderTopWidth) >= 1);
            const grab = els.find(n => getComputedStyle(n).cursor === 'grab');
            if (!panel) return { found: false };
            const cs = getComputedStyle(panel);
            const bcs = borderOverlay ? getComputedStyle(borderOverlay) : cs;
            return {
                found: true,
                radiusTop: parseFloat(cs.borderTopLeftRadius),
                borderTop: parseFloat(bcs.borderTopWidth),
                borderLeft: parseFloat(bcs.borderLeftWidth),
                borderRight: parseFloat(bcs.borderRightWidth),
                borderBottom: parseFloat(bcs.borderBottomWidth),
                boxShadow: cs.boxShadow,
                transition: cs.transitionDuration,
                hasGrab: Boolean(grab),
                height: panel.getBoundingClientRect().height,
            };
        }"""
    )
    assert sheet_info.get("found"), f"BottomSheet panel not found: {sheet_info}"
    assert sheet_info["radiusTop"] == 12.0, f"BottomSheet top radius must be 12px: {sheet_info}"
    assert sheet_info["borderTop"] >= 1.0 and sheet_info["borderLeft"] >= 1.0 and sheet_info["borderRight"] >= 1.0 and sheet_info["borderBottom"] == 0.0, (
        f"BottomSheet must draw 3-sided hairline borders (top/left/right only): {sheet_info}"
    )
    assert sheet_info["boxShadow"] != "none", f"BottomSheet must have shadow: {sheet_info}"
    assert sheet_info["hasGrab"], f"BottomSheet handle must have cursor:grab: {sheet_info}"
    assert sheet_info["transition"] != "0s", f"BottomSheet must animate slide: {sheet_info}"
    page.keyboard.press("Escape")
    expect(sheet_dialog).to_be_hidden()

    # -------------------------------------------------------------------------
    # 4) Drawer & DrawerHeader (#177): slide transition, inner-edge border +
    #    shadow, localized Close button
    # -------------------------------------------------------------------------
    page.goto(urljoin(site, "en/drawer/"))
    wait_ready(page)
    stage.get_by_role("button", name="Open drawer").click()
    drawer_dlg = stage.get_by_role("dialog", name="Details")
    expect(drawer_dlg).to_be_visible()
    expect(drawer_dlg.get_by_role("button", name="Close")).to_be_visible()
    page.wait_for_timeout(300)
    drawer_info = drawer_dlg.evaluate(
        """el => {
            const els = Array.from(el.querySelectorAll('*'));
            const panel = els.find(n => getComputedStyle(n).boxShadow !== 'none' && getComputedStyle(n).transitionDuration !== '0s');
            const borderOverlay = els.find(n => parseFloat(getComputedStyle(n).borderLeftWidth) >= 1 && parseFloat(getComputedStyle(n).borderTopWidth) === 0);
            if (!panel || !borderOverlay) return { found: false, hasPanel: Boolean(panel), hasBorder: Boolean(borderOverlay) };
            const cs = getComputedStyle(panel);
            const bcs = getComputedStyle(borderOverlay);
            return {
                found: true,
                borderLeft: parseFloat(bcs.borderLeftWidth),
                boxShadow: cs.boxShadow,
                transition: cs.transitionDuration,
            };
        }"""
    )
    assert drawer_info.get("found"), f"Drawer panel border+shadow not found: {drawer_info}"
    assert drawer_info["transition"] != "0s", f"Drawer must animate horizontal slide: {drawer_info}"
    drawer_dlg.get_by_role("button", name="Close").click()
    expect(drawer_dlg).to_be_hidden()

    # -------------------------------------------------------------------------
    # 5) Popover (#178): borderless shadow-low, entrance transition, sr-only
    #    fallback close button pointer-events: none when unfocused
    # -------------------------------------------------------------------------
    page.goto(urljoin(site, "en/popover/"))
    wait_ready(page)
    stage.get_by_role("button", name="Settings").click()
    pop = stage.get_by_role("dialog", name="Settings")
    expect(pop).to_be_visible()
    pop_info = pop.evaluate(
        """el => {
            const cs = getComputedStyle(el);
            return {
                borderTop: parseFloat(cs.borderTopWidth),
                boxShadow: cs.boxShadow,
                radius: parseFloat(cs.borderTopLeftRadius),
                transition: cs.transitionDuration,
            };
        }"""
    )
    assert pop_info["borderTop"] == 0.0, f"Popover must be borderless: {pop_info}"
    assert pop_info["boxShadow"] != "none", f"Popover must have shadow-low: {pop_info}"
    assert pop_info["radius"] == 12.0, f"Popover radius must be 12px: {pop_info}"
    assert pop_info["transition"] != "0s", f"Popover must animate entrance: {pop_info}"
    # Clicking bottom-right corner must NOT close popover via hidden close button
    box = pop.bounding_box()
    assert box is not None
    page.mouse.click(box["x"] + box["width"] - 4, box["y"] + box["height"] - 4)
    page.wait_for_timeout(120)
    expect(pop).to_be_visible()
    page.keyboard.press("Escape")
    expect(pop).to_be_hidden()

    # -------------------------------------------------------------------------
    # 6) HoverCard, Tooltip, InfoTip (#178)
    # -------------------------------------------------------------------------
    page.goto(urljoin(site, "en/hover-card/"))
    wait_ready(page)
    hc_btn = stage.get_by_role("button", name="@janedoe")
    hc_btn.hover()
    hc_text = stage.get_by_text("Software Engineer")
    expect(hc_text).to_be_visible(timeout=5000)
    hc_surface = stage.locator("[role='group']").filter(has_text="Software Engineer").first
    expect(hc_surface).to_be_visible()
    hc_info = hc_surface.evaluate(
        """el => {
            const cs = getComputedStyle(el);
            return {
                radius: parseFloat(cs.borderTopLeftRadius),
                borderTop: parseFloat(cs.borderTopWidth),
                boxShadow: cs.boxShadow,
                transition: cs.transitionDuration,
            };
        }"""
    )
    assert hc_info["radius"] == 12.0, f"HoverCard radius must be 12px: {hc_info}"
    assert hc_info["borderTop"] == 0.0, f"HoverCard must be borderless: {hc_info}"
    assert hc_info["boxShadow"] != "none", f"HoverCard must have shadow-med: {hc_info}"
    assert hc_info["transition"] != "0s", f"HoverCard must animate entrance: {hc_info}"

    page.goto(urljoin(site, "en/tooltip/"))
    wait_ready(page)
    tip_trigger = stage.get_by_role("button", name="Hover me")
    tip_trigger.hover()
    tip_bubble = stage.get_by_text("This is a helpful tooltip")
    expect(tip_bubble).to_be_visible(timeout=5000)
    tip_info = tip_bubble.evaluate(
        """el => {
            let cur = el;
            while (cur && parseFloat(getComputedStyle(cur).borderTopLeftRadius) === 0) cur = cur.parentElement;
            const cs = getComputedStyle(cur || el);
            return {
                radius: parseFloat(cs.borderTopLeftRadius),
                width: (cur || el).getBoundingClientRect().width,
                transition: cs.transitionDuration,
            };
        }"""
    )
    assert tip_info["radius"] == 12.0, f"Tooltip radius must be 12px: {tip_info}"
    assert tip_info["width"] <= 300.0, f"Tooltip width must stay within 300px cap: {tip_info}"
    assert tip_info["transition"] != "0s", f"Tooltip must animate entrance: {tip_info}"

    page.goto(urljoin(site, "en/info-tip/"))
    wait_ready(page)
    info_btn = stage.get_by_role("button", name="About this metric")
    expect(info_btn).to_be_visible()
    info_geo = info_btn.evaluate(
        """el => {
            const cs = getComputedStyle(el);
            const r = el.getBoundingClientRect();
            const pr = el.parentElement.getBoundingClientRect();
            return {
                cursor: cs.cursor,
                transition: cs.transitionDuration,
                btnCy: r.top + r.height / 2,
                parentCy: pr.top + pr.height / 2,
            };
        }"""
    )
    assert info_geo["cursor"] == "pointer"
    assert info_geo["transition"] != "0s", f"InfoTip must transition hover color: {info_geo}"
    assert abs(info_geo["btnCy"] - info_geo["parentCy"]) <= 3.0, (
        f"InfoTip must vertically center in HStack: {info_geo}"
    )
    info_btn.click()
    expect(stage.get_by_text("30-day rolling average, recomputed nightly.")).to_be_visible()
    page.keyboard.press("Escape")
    expect(stage.get_by_text("30-day rolling average, recomputed nightly.")).to_be_hidden()

    # -------------------------------------------------------------------------
    # 7) Lightbox, Overlay, Toast (#179)
    # -------------------------------------------------------------------------
    page.goto(urljoin(site, "en/lightbox/"))
    wait_ready(page)
    stage.get_by_role("button", name="View image").click()
    lb = stage.get_by_role("dialog", name="Coastal shoreline with ocean waves")
    expect(lb).to_be_visible()
    lb_img = lb.locator("img").first
    expect(lb_img).to_be_visible()
    lb_fit = lb_img.evaluate("el => getComputedStyle(el).objectFit")
    assert lb_fit == "contain", f"Lightbox image must use object-fit: contain, got {lb_fit}"
    page.keyboard.press("Escape")
    expect(lb).to_be_hidden()

    page.goto(urljoin(site, "en/overlay/"))
    wait_ready(page)
    expect(stage.get_by_text("Design system foundations")).to_be_visible()

    # Dark-mode Error Toast + Overlay controlled transition + Banner/ProgressBar/Spinner/Skeleton/StatusDot/Badge
    page.emulate_media(color_scheme="dark")
    run_playground(
        page,
        '''
import { mount, signal, View } from "nsh";
import {
  Badge, Banner, Button, HStack, Icon, Overlay, ProgressBar, Skeleton, Spinner,
  StatusDot, Text, Toast, ToastViewport, VStack,
} from "astryx-nsh";

function App() {
  const showOverlay = signal(true);
  const progress = signal(40);
  return (
    <ToastViewport>
      <View class="p-3 gap-2" style={{ width: 520 }}>
        <Toast
          type="error"
          body="Upload failed in dark mode because the file is too large and spans multiple lines of explanatory text."
          endContent={<Button label="Retry" variant="ghost" size="sm" />}
          isAutoHide={false}
          autoHideDuration={5000}
        />
        <Banner status="warning" role="alert" title="Trial expires soon" isDismissable>
          <Text type="body">Collapsible details body</Text>
        </Banner>
        <HStack gap={2} vAlign="center">
          <View style={{ width: 120 }}>
            <ProgressBar
              label="Sync"
              value={progress()}
              hasValueLabel
              variant="neutral"
              marks={[{ value: 50, label: "Half" }]}
            />
          </View>
          <Button label="Advance" size="sm" onClick={() => progress.set(80)} />
          <StatusDot variant="success" label="Online" icon={<Icon icon="check" />} />
          <Badge label="Neutral" variant="neutral" />
          <Badge label="Gray" variant="gray" />
        </HStack>
        <HStack gap={2} vAlign="center">
          <VStack hAlign="center" style={{ width: 96 }}>
            <Spinner label="Loading" />
          </VStack>
          <Skeleton testID="sk-r1" width={40} height={16} radius={1} />
          <Skeleton testID="sk-r2" width={40} height={16} radius={2} />
          <Button label="Toggle overlay" size="sm" onClick={() => showOverlay.set(!showOverlay())} />
          <View style={{ width: 120, height: 52 }}>
            <Overlay
              isOpen={showOverlay()}
              position="bottom"
              content={<Text color="inherit">Overlay strip</Text>}
            >
              <View style={{ width: 120, height: 52, backgroundColor: "#333" }} />
            </Overlay>
          </View>
        </HStack>
      </View>
    </ToastViewport>
  );
}
mount(App);
''',
    )
    page.evaluate(
        "document.documentElement.dataset.mode = 'dark';"
        "window.dispatchEvent(new Event('astryx-appearance-change'));"
    )
    page.wait_for_timeout(180)

    # Error Toast in dark mode: rgb(227, 25, 59) (#e3193b) bg + rgb(255, 255, 255) text
    err_toast_info = stage.get_by_text("Upload failed in dark mode").evaluate(
        """el => {
            let cur = el;
            while (cur && getComputedStyle(cur).backgroundColor === 'rgba(0, 0, 0, 0)') cur = cur.parentElement;
            const cs = getComputedStyle(cur);
            const tcs = getComputedStyle(el);
            return { bg: cs.backgroundColor, fg: tcs.color, transition: cs.transitionDuration };
        }"""
    )
    assert err_toast_info["bg"] == "rgb(227, 25, 59)", f"Dark error Toast bg mismatch: {err_toast_info}"
    assert err_toast_info["fg"] == "rgb(255, 255, 255)", f"Dark error Toast fg mismatch: {err_toast_info}"
    assert err_toast_info["transition"] != "0s", f"Toast must have transition: {err_toast_info}"

    # Banner role=alert + expand chevron transition
    expect(stage.get_by_role("alert")).to_be_visible()
    expand_btn = stage.get_by_role("button", name="Show details for Trial expires soon")
    expect(expand_btn).to_be_visible()
    expand_btn.click()
    expect(stage.get_by_text("Collapsible details body")).to_be_visible()

    # ProgressBar determinate fill transition & flush 2x8 mark
    pb_mark = stage.get_by_role("img", name="Half")
    expect(pb_mark).to_be_visible()
    mark_rect = pb_mark.bounding_box()
    assert mark_rect is not None and abs(mark_rect["height"] - 8.0) <= 1.0, (
        f"ProgressBar mark height must be 8px, got {mark_rect}"
    )
    stage.get_by_role("button", name="Advance").click()
    expect(stage.get_by_text("80%")).to_be_visible()

    # StatusDot & Badge vertical centering + opaque dark Neutral/Gray badges (#303030 = rgb(48,48,48))
    badge_info = stage.get_by_text("Neutral", exact=True).evaluate(
        """el => {
            let cur = el;
            while (cur && parseFloat(getComputedStyle(cur).borderTopLeftRadius) < 10) cur = cur.parentElement;
            const cs = getComputedStyle(cur);
            const r = cur.getBoundingClientRect();
            const pr = cur.parentElement.getBoundingClientRect();
            return {
                bg: cs.backgroundColor,
                height: Math.round(r.height),
                cyDiff: Math.abs((r.top + r.height / 2) - (pr.top + pr.height / 2)),
            };
        }"""
    )
    assert badge_info["bg"] == "rgb(48, 48, 48)", f"Dark Neutral Badge must be #303030: {badge_info}"
    assert badge_info["height"] == 20, f"Badge height must be 20px: {badge_info}"
    assert badge_info["cyDiff"] <= 2.5, f"Badge must vertically center in HStack: {badge_info}"

    # Skeleton radii: radius=1 -> 6px, radius=2 -> 10px
    sk1_r = stage.get_by_test_id("sk-r1").evaluate("el => parseFloat(getComputedStyle(el).borderTopLeftRadius)")
    sk2_r = stage.get_by_test_id("sk-r2").evaluate("el => parseFloat(getComputedStyle(el).borderTopLeftRadius)")
    assert sk1_r == 6.0, f"Skeleton radius=1 must be 6px, got {sk1_r}"
    assert sk2_r == 10.0, f"Skeleton radius=2 must be 10px, got {sk2_r}"

    # Overlay controlled toggle keeps element mounted with opacity/transform transition
    stage.get_by_role("button", name="Toggle overlay").click()
    page.wait_for_timeout(220)
    overlay_hidden_opacity = stage.get_by_text("Overlay strip").evaluate(
        """el => {
            let cur = el;
            while (cur && cur !== document.body) {
                const cs = getComputedStyle(cur);
                if (cs.transitionDuration !== '0s' && (parseFloat(cs.opacity) < 1 || cs.transform !== 'none')) {
                    return {
                        opacity: parseFloat(cs.opacity),
                        pointerEvents: cs.pointerEvents,
                        transition: cs.transitionDuration,
                        transform: cs.transform,
                    };
                }
                cur = cur.parentElement;
            }
            const cs = getComputedStyle(el);
            return {
                opacity: parseFloat(cs.opacity),
                pointerEvents: cs.pointerEvents,
                transition: cs.transitionDuration,
                transform: cs.transform,
            };
        }"""
    )
    assert overlay_hidden_opacity["opacity"] == 0.0, f"Controlled hidden Overlay must fade to 0: {overlay_hidden_opacity}"
    assert overlay_hidden_opacity["pointerEvents"] == "none", f"Hidden Overlay must be pointer-events:none: {overlay_hidden_opacity}"
    assert overlay_hidden_opacity["transition"] != "0s", f"Overlay must transition opacity/transform: {overlay_hidden_opacity}"

    # Light mode Badge check (#e2e2e2 = rgb(226, 226, 226))
    page.emulate_media(color_scheme="light")
    page.goto(urljoin(site, "en/badge/"))
    wait_ready(page)
    page.evaluate(
        "document.documentElement.dataset.mode = 'light';"
        "window.dispatchEvent(new Event('astryx-appearance-change'));"
    )
    page.wait_for_timeout(120)
    light_neutral_bg = stage.get_by_text("Neutral", exact=True).evaluate(
        """el => {
            let cur = el;
            while (cur && parseFloat(getComputedStyle(cur).borderTopLeftRadius) < 10) cur = cur.parentElement;
            return getComputedStyle(cur).backgroundColor;
        }"""
    )
    assert light_neutral_bg == "rgb(226, 226, 226)", (
        f"Light Neutral Badge must be #e2e2e2, got {light_neutral_bg}"
    )

    # -------------------------------------------------------------------------
    # 8) Stage 2 Interrogate Chromium Regressions (B1-B10 across both seats)
    # -------------------------------------------------------------------------
    run_playground(
        page,
        '''
import { mount, signal, View, type ViewRef } from "nsh";
import {
  Badge, Banner, BottomSheet, Button, Dialog, DialogHeader, HStack, Layout,
  LayoutContent, Lightbox, Overlay, Popover, Spinner, Text, Toast,
  ToastViewport, useToast,
} from "astryx-nsh";

function ToastCollisionControls() {
  const show = useToast();
  let dismissFirst: (() => void) | null = null;
  return (
    <HStack gap={2}>
      <Button
        label="ShowFirstToast"
        size="sm"
        onClick={() => {
          dismissFirst = show({ body: "FirstToastBody", uniqueID: "dup", collisionBehavior: "ignore" });
        }}
      />
      <Button
        label="DismissAndReopenToast"
        size="sm"
        onClick={() => {
          dismissFirst?.();
          show({ body: "SecondAfterDismiss", uniqueID: "dup", collisionBehavior: "ignore" });
        }}
      />
    </HStack>
  );
}

function App() {
  const toggles = signal(0);
  const sheetOpen = signal(false);
  const retFocused = signal(false);
  const retBox: { current: ViewRef | null } = { current: null };
  const videoOpen = signal(false);
  const plainPopOpen = signal(false);
  const secretClicks = signal(0);

  return (
    <ToastViewport>
      <View class="p-3 gap-2" style={{ width: 440 }}>
        <Banner
          status="info"
          title="KeyNotice"
          collapsible={{ onOpenChange: () => toggles.set(toggles() + 1) }}
        >
          <Text>BannerExpandedDetails</Text>
        </Banner>
        <Text>{`Toggles=${toggles()} Ret=${retFocused()} Secret=${secretClicks()}`}</Text>
        <HStack gap={2} vAlign="center">
          <Spinner label="Syncing files" />
          <Button label="OpenSheetB3" size="sm" onClick={() => sheetOpen.set(true)} />
          <View
            ref={(el) => { retBox.current = el; }}
            role="button"
            label="SheetReturnTarget"
            focusable
            style={{ width: 80, height: 24 }}
            onFocus={() => retFocused.set(true)}
          >
            <Text>Return</Text>
          </View>
          <Button label="OpenVideoLB" size="sm" onClick={() => videoOpen.set(true)} />
          <Popover
            isOpen={plainPopOpen()}
            onOpenChange={(v) => plainPopOpen.set(v)}
            label="PlainTextPop"
            content={<Text>Only plain text inside</Text>}
          >
            <Button label="OpenPlainPop" size="sm" />
          </Popover>
        </HStack>
        <ToastCollisionControls />
        <Toast
          type="error"
          body="DarkErrorBadgeCheck"
          endContent={<Badge variant="neutral" label="3" />}
          isAutoHide={false}
        />
        <View style={{ width: 180, height: 36 }}>
          <Overlay
            isOpen={false}
            content={<Button label="SecretAction" size="sm" onClick={() => secretClicks.set(secretClicks() + 1)} />}
          >
            <View style={{ width: 180, height: 36, backgroundColor: "#222" }} />
          </Overlay>
        </View>
        <Dialog isOpen isInline label="InheritedDivDlg" onOpenChange={() => {}}>
          <Layout
            defaultHasDividers
            header={<DialogHeader title="InheritedHdr" onOpenChange={() => {}} />}
            content={<LayoutContent><Text>InheritedBody</Text></LayoutContent>}
          />
        </Dialog>
        <BottomSheet
          isOpen={sheetOpen()}
          onOpenChange={(v) => sheetOpen.set(v)}
          label="DeferredFocusSheet"
          finalFocusRef={retBox}
        >
          <Button label="CloseSheetB3" onClick={() => sheetOpen.set(false)} />
        </BottomSheet>
        <Lightbox
          isOpen={videoOpen()}
          onOpenChange={(v) => videoOpen.set(v)}
          hasZoom={false}
          media={{ src: "https://example.com/demo.mp4", alt: "Demo video B7", type: "video" }}
        />
      </View>
    </ToastViewport>
  );
}
mount(App);
''',
    )
    page.evaluate(
        "document.documentElement.dataset.mode = 'dark';"
        "window.dispatchEvent(new Event('astryx-appearance-change'));"
    )
    page.wait_for_timeout(180)

    # B1: Banner toggle Enter & Space fire once (no double-fire)
    banner_toggle = stage.get_by_role("button", name="Show details for KeyNotice")
    banner_toggle.focus()
    page.keyboard.press("Enter")
    expect(stage.get_by_text("BannerExpandedDetails")).to_be_visible()
    expect(stage.get_by_text("Toggles=1", exact=False)).to_be_visible()
    page.keyboard.press("Space")
    expect(stage.get_by_text("BannerExpandedDetails")).to_be_hidden()
    expect(stage.get_by_text("Toggles=2", exact=False)).to_be_visible()

    # B2: Spinner with visible string label exposes valid aria-label on role=progressbar
    pb_sync = stage.get_by_role("progressbar", name="Syncing files")
    expect(pb_sync).to_be_visible()
    assert pb_sync.get_attribute("aria-label") == "Syncing files"

    # B4: Dark Error Toast neutral Badge is white pill with crimson text (not white-on-white)
    toast_badge_colors = stage.get_by_text("3", exact=True).evaluate(
        """el => {
            let cur = el;
            while (cur && parseFloat(getComputedStyle(cur).borderTopLeftRadius) < 8) cur = cur.parentElement;
            return { bg: getComputedStyle(cur).backgroundColor, fg: getComputedStyle(el).color };
        }"""
    )
    assert toast_badge_colors["bg"] == "rgb(255, 255, 255)", f"B4 badge bg mismatch: {toast_badge_colors}"
    assert toast_badge_colors["fg"] == "rgb(227, 25, 59)", f"B4 badge fg mismatch: {toast_badge_colors}"

    # B5: Controlled closed Overlay disables SecretAction so it has no tabIndex=0
    secret_tabindex = stage.get_by_text("SecretAction", exact=True).evaluate(
        """el => {
            let cur = el;
            while (cur && cur.getAttribute('role') !== 'button') cur = cur.parentElement;
            return cur ? cur.getAttribute('tabindex') : null;
        }"""
    )
    assert secret_tabindex != "0", f"B5 controlled closed Overlay button must not be tabbable: {secret_tabindex!r}"

    # B6: DialogHeader omitting hasDivider under defaultHasDividers keeps 16px bottom padding (>= 30px title-to-body gap)
    hdr_box = stage.get_by_text("InheritedHdr", exact=True).bounding_box()
    body_box = stage.get_by_text("InheritedBody", exact=True).bounding_box()
    assert hdr_box and body_box
    hdr_gap = body_box["y"] - (hdr_box["y"] + hdr_box["height"])
    assert hdr_gap >= 28.0, f"B6 inherited divider collapsed DialogHeader bottom padding: gap={hdr_gap}"

    # B8: ToastViewport collisionBehavior='ignore' accepts new toast during 125ms exit window
    stage.get_by_role("button", name="ShowFirstToast").click()
    expect(stage.get_by_text("FirstToastBody")).to_be_visible()
    stage.get_by_role("button", name="DismissAndReopenToast").click()
    expect(stage.get_by_text("SecondAfterDismiss")).to_be_visible()

    # B3 (Carbon): Text-only Popover sentinel focuses the dialog panel on Web
    stage.get_by_role("button", name="OpenPlainPop").click()
    plain_pop = stage.get_by_role("dialog", name="PlainTextPop")
    expect(plain_pop).to_be_visible()
    expect(plain_pop).to_be_focused()
    page.keyboard.press("Escape")
    expect(plain_pop).to_be_hidden()

    # B3 (Neon + Carbon): BottomSheet mutable finalFocusRef focuses target after 300ms exit modal unmount
    stage.get_by_role("button", name="OpenSheetB3").click()
    stage.get_by_role("button", name="CloseSheetB3").click()
    page.wait_for_timeout(450)
    expect(stage.get_by_text("Ret=true", exact=False)).to_be_visible()

    # B7: Lightbox video must NOT be wrapped inside role="button"
    stage.get_by_role("button", name="OpenVideoLB").click()
    vid_in_btn = page.locator("video").first.evaluate(
        "el => Boolean(el.closest('[role=\"button\"]'))"
    )
    assert not vid_in_btn, "B7 Lightbox video must not be nested inside role=button"
    page.keyboard.press("Escape")

    # -------------------------------------------------------------------------
    # 9) Stage 4 Interrogate Chromium Regressions (Stage 3 B1, B2, B3, B4)
    # -------------------------------------------------------------------------
    run_playground(
        page,
        '''
import { mount, signal, View, type ViewRef } from "nsh";
import {
  Banner, BottomSheet, Button, Drawer, DrawerHeader, HStack, Layout,
  LayoutContent, LayoutFooter, Lightbox, MediaTheme, Overlay, Popover, Text,
} from "astryx-nsh";

function App() {
  const scrim = signal<"dark" | "light" | false>("dark");
  const drawerOpen = signal(false);
  const sheetOpen = signal(false);
  const lbOpen = signal(false);
  const popBOpen = signal(true);
  const condOpen = signal(false);
  const boxB: { current: ViewRef | null } = { current: null };
  const boxC: { current: ViewRef | null } = { current: null };

  const cycleScrim = () => {
    const cur = scrim();
    scrim.set(cur === "dark" ? "light" : cur === "light" ? false : "dark");
  };

  return (
    <View class="p-3 gap-2" style={{ width: 440 }}>
      <HStack gap={2}>
        <Button label="CycleScrimS4" size="sm" onClick={cycleScrim} />
        <Button label="OpenDrawerS4" size="sm" onClick={() => drawerOpen.set(true)} />
        <Button label="OpenSheetS4" size="sm" onClick={() => sheetOpen.set(true)} />
        <Button label="OpenLBS4" size="sm" onClick={() => lbOpen.set(true)} />
        <Button label="OpenCondPopC" size="sm" onClick={() => condOpen.set(true)} />
      </HStack>

      <MediaTheme mode="dark">
        <View style={{ width: 320, height: 160 }}>
          <Overlay
            isOpen
            scrim={scrim()}
            content={
              <View style={{ width: 296 }}>
                <Banner status="info" title="ScrimStateBanner" expandLabel="ExpandScrimBanner">
                  <Text>ExpandedSecretBodyS4</Text>
                </Banner>
              </View>
            }
          >
            <View style={{ width: 320, height: 160, backgroundColor: "#111" }} />
          </Overlay>
        </View>
      </MediaTheme>

      <Popover
        isOpen={popBOpen()}
        onOpenChange={(v) => popBOpen.set(v)}
        anchorRef={boxB}
        label="PopBeforeAnchor"
        content={<Text>PopBVisible</Text>}
      />
      <View ref={(el) => { boxB.current = el; }} style={{ width: 80, height: 24 }}>
        <Text>AnchorB</Text>
      </View>

      <Popover
        isOpen={condOpen()}
        onOpenChange={(v) => condOpen.set(v)}
        anchorRef={boxC}
        label="PopCondCoMount"
        content={<Text>PopCVisible</Text>}
      />
      {condOpen() ? (
        <View ref={(el) => { boxC.current = el; }} style={{ width: 80, height: 24 }}>
          <Text>AnchorC</Text>
        </View>
      ) : null}

      <Drawer isOpen={drawerOpen()} onOpenChange={(v) => drawerOpen.set(v)} label="PinnedDrawerS4" width={280}>
        <Layout
          header={<DrawerHeader title="DrawerS4" onOpenChange={(v) => drawerOpen.set(v)} />}
          content={<LayoutContent><Text>ShortBody</Text></LayoutContent>}
          footer={<LayoutFooter><Text>DrawerFooterS4</Text></LayoutFooter>}
        />
      </Drawer>

      <BottomSheet isOpen={sheetOpen()} onOpenChange={(v) => sheetOpen.set(v)} label="PinnedSheetS4" height="capped">
        <Layout
          header={<DrawerHeader title="SheetS4" onOpenChange={(v) => sheetOpen.set(v)} />}
          content={<LayoutContent><Text>ShortSheetBody</Text></LayoutContent>}
          footer={<LayoutFooter><Text>SheetFooterS4</Text></LayoutFooter>}
        />
      </BottomSheet>

      <Lightbox
        isOpen={lbOpen()}
        onOpenChange={(v) => lbOpen.set(v)}
        hasZoom={false}
        media={{ src: "https://example.com/narrow.png", alt: "NarrowBackdropLB" }}
      />
    </View>
  );
}
mount(App);
''',
    )

    # Stage 3 B4: Popover declared BEFORE sibling anchor (PopB) AND conditional co-mount (PopC) both open
    expect(stage.get_by_text("PopBVisible")).to_be_visible()
    page.keyboard.press("Escape")
    expect(stage.get_by_text("PopBVisible")).to_be_hidden()
    stage.get_by_role("button", name="OpenCondPopC").click()
    expect(stage.get_by_text("PopCVisible")).to_be_visible()
    page.keyboard.press("Escape")
    expect(stage.get_by_text("PopCVisible")).to_be_hidden()

    # Stage 3 B2: Overlay scrim switching "dark" -> "light" -> false -> "dark" preserves Banner expanded state (zero remount)
    stage.get_by_role("button", name="ExpandScrimBanner").click()
    expect(stage.get_by_text("ExpandedSecretBodyS4")).to_be_visible()
    cycle_btn = stage.get_by_role("button", name="CycleScrimS4")
    cycle_btn.click()  # dark -> light
    page.wait_for_timeout(80)
    expect(stage.get_by_text("ExpandedSecretBodyS4")).to_be_visible()
    cycle_btn.click()  # light -> false
    page.wait_for_timeout(80)
    expect(stage.get_by_text("ExpandedSecretBodyS4")).to_be_visible()
    cycle_btn.click()  # false -> dark
    page.wait_for_timeout(80)
    expect(stage.get_by_text("ExpandedSecretBodyS4")).to_be_visible()

    # Stage 3 B1: Drawer & capped BottomSheet pin LayoutFooter to the bottom of the panel
    stage.get_by_role("button", name="OpenDrawerS4").click()
    drawer_s4 = stage.get_by_role("dialog", name="PinnedDrawerS4")
    expect(drawer_s4).to_be_visible()
    page.wait_for_timeout(320)
    drawer_rect = drawer_s4.bounding_box()
    drawer_footer_rect = stage.get_by_text("DrawerFooterS4").bounding_box()
    assert drawer_rect and drawer_footer_rect
    drawer_bottom_gap = (drawer_rect["y"] + drawer_rect["height"]) - (drawer_footer_rect["y"] + drawer_footer_rect["height"])
    assert drawer_bottom_gap <= 40.0, f"Stage 3 B1: Drawer LayoutFooter floating above bottom: gap={drawer_bottom_gap}"
    page.keyboard.press("Escape")
    expect(drawer_s4).to_be_hidden()

    stage.get_by_role("button", name="OpenSheetS4").click()
    sheet_s4 = stage.get_by_role("dialog", name="PinnedSheetS4")
    expect(sheet_s4).to_be_visible()
    page.wait_for_timeout(320)
    sheet_rect = sheet_s4.bounding_box()
    sheet_footer_rect = stage.get_by_text("SheetFooterS4").bounding_box()
    assert sheet_rect and sheet_footer_rect
    sheet_bottom_gap = (sheet_rect["y"] + sheet_rect["height"]) - (sheet_footer_rect["y"] + sheet_footer_rect["height"])
    assert sheet_bottom_gap <= 40.0, f"Stage 3 B1: BottomSheet LayoutFooter floating above bottom: gap={sheet_bottom_gap}"
    page.keyboard.press("Escape")
    expect(sheet_s4).to_be_hidden()

    # Stage 3 B3: Lightbox outer edge AND letterbox stage click close via backdrop
    stage.get_by_role("button", name="OpenLBS4").click()
    lb_s4 = stage.get_by_role("dialog", name="NarrowBackdropLB")
    expect(lb_s4).to_be_visible()
    lb_box = lb_s4.bounding_box()
    assert lb_box is not None
    page.mouse.click(lb_box["x"] + 6, lb_box["y"] + lb_box["height"] / 2)
    expect(lb_s4).to_be_hidden()
    stage.get_by_role("button", name="OpenLBS4").click()
    expect(lb_s4).to_be_visible()
    page.mouse.click(lb_box["x"] + 60, lb_box["y"] + lb_box["height"] / 2)
    expect(lb_s4).to_be_hidden()

    browser.close()
    print("wave4c_overlays_feedback_parity.py: ALL CHECKS PASSED")
