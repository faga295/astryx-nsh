"""Playwright Chromium E2E parity checks for Wave 5-B (#131, #184, #111, #185, W1-C).

Covers ChatComposer, ChatMessage, ChatToolCalls, ChatLayout, ChatDictation,
InternationalizationProvider, Layer, MediaTheme, SyntaxTheme and VisuallyHidden.
"""
import os
import re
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
    change = page.locator("#status[data-state='ready']")
    change.wait_for(state="visible", timeout=30000)
    page.wait_for_timeout(250)


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.environ.get("CHROMIUM") or None)
    context = browser.new_context(viewport={"width": 1280, "height": 900})
    page = context.new_page()
    stage = page.locator("#stage")

    # ---------------------------------------------------------------------
    # W1-C: chat-composer-token-element loads from WASM with zero console errors
    # ---------------------------------------------------------------------
    token_errors = []
    page.on("pageerror", lambda err: token_errors.append(f"pageerror: {err}"))
    page.on(
        "console",
        lambda msg: token_errors.append(f"console.{msg.type}: {msg.text}")
        if msg.type == "error"
        else None,
    )
    page.goto(urljoin(site, "en/chat-composer-token-element/"))
    wait_ready(page)
    expect(stage.get_by_text("Preset badge tokens")).to_be_visible()
    expect(stage.get_by_text("@astryx").first).to_be_visible()
    assert not token_errors, f"chat-composer-token-element console errors: {token_errors}"

    # ---------------------------------------------------------------------
    # #131 + #184: ChatComposer geometry, 14/22 editor, circular Send, no nested button
    # ---------------------------------------------------------------------
    page.goto(urljoin(site, "en/chat-composer/"))
    wait_ready(page)
    composer_info = page.evaluate(
        """() => {
          const st = document.querySelector('#stage');
          const divs = [...st.querySelectorAll('div')];
          const el = divs.find(e => {
            const cs = getComputedStyle(e);
            const r = e.getBoundingClientRect();
            return parseFloat(cs.borderTopLeftRadius) === 28 && r.width > 300 && r.height > 80 && r.height < 95;
          });
          if (!el) return null;
          const cs = getComputedStyle(el);
          const textarea = st.querySelector('textarea');
          const tcs = textarea ? getComputedStyle(textarea) : null;
          return {
            height: el.getBoundingClientRect().height,
            width: el.getBoundingClientRect().width,
            radius: parseFloat(cs.borderTopLeftRadius),
            border: parseFloat(cs.borderTopWidth),
            shadow: cs.boxShadow,
            cursor: cs.cursor,
            role: el.getAttribute('role'),
            textareaFont: tcs ? tcs.fontSize : null,
            textareaLine: tcs ? tcs.lineHeight : null,
            textareaHeight: textarea ? textarea.getBoundingClientRect().height : null,
          };
        }"""
    )
    assert composer_info, "28px ChatComposer surface not found"
    assert abs(composer_info["height"] - 86.0) <= 1.0, composer_info
    assert composer_info["border"] == 0.0, composer_info
    assert "2px 4px" in composer_info["shadow"] and "4px 8px" in composer_info["shadow"], composer_info
    assert composer_info["cursor"] == "text", composer_info
    assert composer_info["role"] == "group", composer_info
    assert composer_info["textareaFont"] == "14px", composer_info
    assert composer_info["textareaLine"] == "22px", composer_info
    assert abs(composer_info["textareaHeight"] - 22.0) <= 1.5, composer_info

    buttons = stage.locator("[role='button']")
    labels = buttons.evaluate_all(
        "els => els.map(e => (e.getAttribute('aria-label') || e.textContent || '').trim())"
    )
    assert all(labels), f"ChatComposer has unnamed role=button wrapper: {labels}"

    textarea = stage.locator("textarea")
    textarea.fill("Hello composer")
    send = stage.get_by_role("button", name="Send")
    expect(send).to_be_enabled()
    send_box = send.bounding_box()
    assert send_box and abs(send_box["width"] - 32) <= 0.5 and abs(send_box["height"] - 32) <= 0.5, send_box
    send_style = send.evaluate(
        "el => ({r: parseFloat(getComputedStyle(el).borderTopLeftRadius), cursor: getComputedStyle(el).cursor})"
    )
    assert send_style["r"] >= 16.0, send_style
    assert send_style["cursor"] == "pointer", send_style
    send.click()
    expect(stage.get_by_text("Sent: Hello composer")).to_be_visible()

    # ---------------------------------------------------------------------
    # #131: ChatMessageBubble 28px / grouped 6px radii + metadata rhythm
    # ---------------------------------------------------------------------
    page.goto(urljoin(site, "en/chat-message/"))
    wait_ready(page)
    bubble_info = page.evaluate(
        """() => {
          const els = [...document.querySelectorAll('#stage div')];
          const radii = els.map(e => {
            const cs = getComputedStyle(e);
            return [cs.borderTopLeftRadius, cs.borderTopRightRadius, cs.borderBottomRightRadius, cs.borderBottomLeftRadius].map(parseFloat);
          });
          return {
            full28: radii.filter(r => r.some(v => v === 28)).length,
            grouped6: radii.filter(r => r.some(v => v === 6)).length,
          };
        }"""
    )
    assert bubble_info["full28"] >= 2, bubble_info
    assert bubble_info["grouped6"] >= 1, bubble_info

    page.goto(urljoin(site, "en/chat-message-metadata/"))
    wait_ready(page)
    meta_info = page.evaluate(
        """() => {
          const els = [...document.querySelectorAll('#stage *')];
          const row = els.find(e => {
            const t = (e.textContent || '');
            return t.includes('2:30') && t.includes('Failed');
          });
          if (!row) return null;
          const cs = getComputedStyle(row);
          return { lineHeight: cs.lineHeight };
        }"""
    )
    assert meta_info, "metadata row missing"
    assert meta_info["lineHeight"] == "20px", meta_info

    # ---------------------------------------------------------------------
    # #131 + #184: ChatToolCalls compact rows, wrench icon, expand/chevron motion
    # ---------------------------------------------------------------------
    page.goto(urljoin(site, "en/chat-tool-calls/"))
    wait_ready(page)
    disclosure = stage.get_by_role("button", name="3 tool calls")
    expect(disclosure).to_be_visible()
    dbox = disclosure.bounding_box()
    assert dbox and dbox["height"] <= 26 and dbox["width"] <= 320, dbox
    expect(disclosure).to_have_attribute("aria-expanded", "true")
    assert stage.locator("img[src*='wrench']").count() >= 1, "wrench icon missing from ChatToolCalls"
    assert stage.locator("img[src*='check']").count() >= 1, "success icon missing from ChatToolCalls"
    assert stage.get_by_text("bash").first.is_visible()
    assert stage.get_by_text("git diff --stat").first.is_visible()
    assert stage.get_by_text("+12").first.is_visible()
    assert stage.get_by_text("-3").first.is_visible()

    def chevron_transform() -> str:
        return stage.locator("img[src*='chevron']").first.evaluate(
            """el => {
              let node = el.parentElement;
              while (node) {
                const cs = getComputedStyle(node);
                if (cs.transitionProperty.includes('transform')) return cs.transform;
                node = node.parentElement;
              }
              return 'none';
            }"""
        )

    chevron_transform_before = chevron_transform()
    disclosure.click()
    expect(disclosure).to_have_attribute("aria-expanded", "false")
    page.wait_for_timeout(220)
    chevron_transform_after = chevron_transform()
    assert chevron_transform_after != chevron_transform_before, (
        chevron_transform_before,
        chevron_transform_after,
    )
    grid_transition = stage.locator("[aria-controls]").first.evaluate(
        """el => {
          const id = el.getAttribute('aria-controls');
          const panel = document.getElementById(id);
          const cs = panel ? getComputedStyle(panel) : null;
          return cs ? { duration: cs.transitionDuration, property: cs.transitionProperty } : null;
        }"""
    )
    assert grid_transition, "tool calls panel missing"
    assert any(float(d.removesuffix("s")) >= 0.29 for d in grid_transition["duration"].split(",")), grid_transition
    disclosure.click()
    expect(disclosure).to_have_attribute("aria-expanded", "true")

    # ---------------------------------------------------------------------
    # #184: ChatLayoutScrollButton fade/pill geometry, cursor and disabled state
    # ---------------------------------------------------------------------
    page.goto(urljoin(site, "en/chat-layout-scroll-button/"))
    wait_ready(page)
    page.get_by_role("button", name="Add unread").click()
    scroll_btn = stage.get_by_role("button", name="Arc", exact=False)
    to_bottom = stage.locator("[role='button']").filter(has_text=re.compile("1 new message|Scroll to bottom"))
    expect(to_bottom.first).to_be_visible()
    to_bottom.first.click()
    page.wait_for_timeout(220)
    page.get_by_role("button", name="Hide").click()
    page.wait_for_timeout(220)
    # Hidden pill remains mounted but inert/non-interactive/out of tab order.
    hidden_info = page.evaluate(
        """() => {
          const st = document.querySelector('#stage');
          const buttons = [...st.querySelectorAll('[role=button]')];
          const scroll = buttons.find(e => (e.getAttribute('aria-label') || '').includes('Scroll to bottom') || (e.textContent || '').includes('Scroll to bottom'));
          if (!scroll) return null;
          const pill = scroll.parentElement;
          const cs = getComputedStyle(pill);
          const scs = getComputedStyle(scroll);
          return {
            pillOpacity: parseFloat(cs.opacity),
            pillPointer: cs.pointerEvents,
            buttonPointer: scs.pointerEvents,
            disabled: scroll.getAttribute('aria-disabled'),
            transition: cs.transitionDuration,
          };
        }"""
    )
    assert hidden_info, "scroll-to-bottom element missing"
    assert hidden_info["pillOpacity"] == 0.0, hidden_info
    assert hidden_info["buttonPointer"] == "none" or hidden_info["disabled"] == "true", hidden_info

    # ---------------------------------------------------------------------
    # #184: ChatDictationButton equalizer transition + mic cursor
    # ---------------------------------------------------------------------
    page.goto(urljoin(site, "en/chat-dictation-button/"))
    wait_ready(page)
    mic = stage.get_by_role("button", name="Start dictation")
    expect(mic).to_be_visible()
    assert mic.evaluate("el => getComputedStyle(el).cursor") == "pointer"
    mic.click()
    page.wait_for_timeout(220)
    bar_info = page.evaluate(
        """() => {
          const st = document.querySelector('#stage');
          const bars = [...st.querySelectorAll('div')].filter(e => getComputedStyle(e).transform.startsWith('matrix(1, 0, 0,'));
          const bar = bars[0];
          if (!bar) return null;
          const cs = getComputedStyle(bar);
          return {
            count: bars.length,
            transitionDuration: cs.transitionDuration,
            transitionProperty: cs.transitionProperty,
            origin: cs.transformOrigin,
            transform: cs.transform,
          };
        }"""
    )
    assert bar_info and bar_info["count"] >= 3, bar_info
    assert "0.06s" in bar_info["transitionDuration"], bar_info
    assert "transform" in bar_info["transitionProperty"], bar_info

    # ---------------------------------------------------------------------
    # #111: French shipped catalog translates Rust Selector placeholder
    # ---------------------------------------------------------------------
    page.goto(urljoin(site, "en/internationalization-provider/"))
    wait_ready(page)
    stage.get_by_role("radio", name="FR").click()
    expect(stage.get_by_text("Sélectionner…")).to_be_visible()

    # JS messages/overrides catalogs propagate into Rust controls too.
    run_playground(
        page,
        """
import { mount, View } from "nsh";
import { InternationalizationProvider, Selector } from "astryx-nsh";
mount(() => (
  <View class="p-4" style={{ width: 360 }}>
    <InternationalizationProvider
      locale="fr"
      messages={{ fr: { "@astryx.selector.placeholder": "Choisir une région…" } }}
      overrides={{ fr: { "@astryx.selector.placeholder": "Région à choisir…" } }}
    >
      <Selector label="Billing region" options={[{ value: "emea", label: "EMEA" }]} />
    </InternationalizationProvider>
  </View>
));
""",
    )
    expect(stage.get_by_text("Région à choisir…")).to_be_visible()

    # ---------------------------------------------------------------------
    # #185: LayerProvider hosts toasts, surface is not an unnamed role=button
    # ---------------------------------------------------------------------
    run_playground(
        page,
        """
import { mount, signal, View } from "nsh";
import { Button, LayerProvider, useLayer, useToast, Card, Text, LayerDepthProvider } from "astryx-nsh";
function App() {
  const showToast = useToast();
  const layer = useLayer({ mode: "context", lightDismiss: true });
  return (
    <LayerProvider inset={{ blockStart: 48 }}>
      <View class="p-4 gap-3" style={{ width: 520 }}>
        <Button label="Provider toast" onClick={() => showToast({ body: "Toast from LayerProvider" })} />
        <View ref={layer.ref}>
          <Button label="Open layer" onClick={() => layer.show()} />
        </View>
        {layer.render(
          <LayerDepthProvider>
            <Card padding={3}><Text>Layer body</Text></Card>
          </LayerDepthProvider>,
          { role: "dialog", "aria-label": "Floating panel", placement: "below", alignment: "start", offset: 6 },
        )}
      </View>
    </LayerProvider>
  );
}
mount(App);
""",
    )
    stage.get_by_role("button", name="Provider toast").click()
    expect(stage.get_by_text("Toast from LayerProvider")).to_be_visible()
    stage.get_by_role("button", name="Open layer").click()
    dialog = stage.get_by_role("dialog", name="Floating panel")
    expect(dialog).to_be_visible()
    assert dialog.evaluate("el => el.getAttribute('role')") == "dialog"
    unnamed_buttons = stage.locator("[role='button']").evaluate_all(
        "els => els.filter(e => !(e.getAttribute('aria-label') || e.textContent || '').trim()).length"
    )
    assert unnamed_buttons == 0, "Layer surface became an unnamed role=button"

    # ---------------------------------------------------------------------
    # #185: MediaTheme auto luminance on light and dark painted surfaces
    # ---------------------------------------------------------------------
    run_playground(
        page,
        """
import { mount, View } from "nsh";
import { MediaTheme, Text } from "astryx-nsh";
mount(() => (
  <View style={{ padding: 20, gap: 12 }}>
    <View testID="light-surface" style={{ backgroundColor: "#ffffff", padding: 12 }}>
      <MediaTheme mode="auto">
        <Text testID="light-text">Light surface</Text>
      </MediaTheme>
    </View>
    <View testID="dark-surface" style={{ backgroundColor: "#000000", padding: 12 }}>
      <MediaTheme mode="auto">
        <Text testID="dark-text">Dark surface</Text>
      </MediaTheme>
    </View>
  </View>
));
""",
    )
    page.wait_for_function(
        """() => {
          const colorOf = id => {
            const root = document.querySelector(`#stage [data-testid="${id}"]`);
            const span = root && root.querySelector('span');
            return span ? getComputedStyle(span).color : '';
          };
          const sum = value => (value.match(/\d+/g) || []).slice(0, 3).map(Number).reduce((a, b) => a + b, 0);
          const light = sum(colorOf('light-text'));
          const dark = sum(colorOf('dark-text'));
          return light > 0 && light < 300 && dark > 500;
        }""",
        timeout=5000,
    )
    light_color = stage.get_by_test_id("light-text").locator("span").first.evaluate(
        "el => getComputedStyle(el).color"
    )
    dark_color = stage.get_by_test_id("dark-text").locator("span").first.evaluate(
        "el => getComputedStyle(el).color"
    )
    light_sum = sum(int(x) for x in re.findall(r"\d+", light_color)[:3])
    dark_sum = sum(int(x) for x in re.findall(r"\d+", dark_color)[:3])
    assert light_sum < 300, f"Auto on light surface should use dark ink, got {light_color}"
    assert dark_sum > 500, f"Auto on dark surface should use light ink, got {dark_color}"

    # ---------------------------------------------------------------------
    # #185: SyntaxTheme CSS custom-property cascade + concrete diff RGBA
    # ---------------------------------------------------------------------
    page.goto(urljoin(site, "en/syntax-theme/"))
    wait_ready(page)
    syntax_info = page.evaluate(
        """() => {
          const el = document.querySelector('[data-astryx-syntax-theme="one-dark-pro"]');
          if (!el) return null;
          const cs = getComputedStyle(el);
          return {
            keyword: cs.getPropertyValue('--color-syntax-keyword').trim(),
            punctuation: cs.getPropertyValue('--color-syntax-punctuation').trim(),
          };
        }"""
    )
    assert syntax_info, "SyntaxTheme CSS cascade wrapper missing"
    assert syntax_info["keyword"] == "#c678dd", syntax_info
    assert syntax_info["punctuation"] == "#abb2bf", syntax_info

    run_playground(
        page,
        """
import { mount, View, Text } from "nsh";
import { SyntaxTheme, useSyntaxTheme, dracula } from "astryx-nsh";
function Probe() {
  const s = useSyntaxTheme();
  return <Text testID="syntax-probe">{`added=${s?.token("added")} removed=${s?.token("removed")} marker=${s?.token("added-marker")}`}</Text>;
}
mount(() => (
  <View class="p-4">
    <SyntaxTheme theme={dracula}>
      <Probe />
    </SyntaxTheme>
  </View>
));
""",
    )
    probe = stage.get_by_test_id("syntax-probe").inner_text()
    assert "color-mix" not in probe and "var(" not in probe, probe
    added_match = re.search(r"added=(rgba\([^)]+\))", probe)
    removed_match = re.search(r"removed=(rgba\([^)]+\))", probe)
    assert added_match and removed_match, probe
    assert "marker=#f8f8f2" in probe, probe
    assert page.locator('[data-astryx-syntax-theme="dracula"]').count() >= 1

    # ---------------------------------------------------------------------
    # #185: VisuallyHidden clip/margin/foreground and arbitrary aria/data attrs
    # ---------------------------------------------------------------------
    page.goto(urljoin(site, "en/visually-hidden/"))
    wait_ready(page)
    vh_info = page.evaluate(
        """() => {
          const st = document.querySelector('#stage');
          const vh = [...st.querySelectorAll('[role=text]')].find(e => (e.getAttribute('aria-label') || '').includes('Actions available'));
          if (!vh) return null;
          const cs = getComputedStyle(vh);
          return {
            width: vh.getBoundingClientRect().width,
            height: vh.getBoundingClientRect().height,
            margin: cs.margin,
            clipPath: cs.clipPath,
            color: cs.color,
            textColor: (() => {
              const span = vh.querySelector('span');
              return span ? getComputedStyle(span).color : null;
            })(),
          };
        }"""
    )
    assert vh_info, "VisuallyHidden node missing"
    assert abs(vh_info["width"] - 1) < 0.5 and abs(vh_info["height"] - 1) < 0.5, vh_info
    assert vh_info["margin"] == "-1px", vh_info
    assert "inset(100%)" in vh_info["clipPath"], vh_info

    page.evaluate(
        "() => { document.documentElement.dataset.mode = 'dark'; window.dispatchEvent(new CustomEvent('astryx-appearance-change')); }"
    )
    page.wait_for_timeout(200)
    dark_vh_color = page.evaluate(
        """() => {
          const st = document.querySelector('#stage');
          const vh = [...st.querySelectorAll('[role=text]')].find(e => (e.getAttribute('aria-label') || '').includes('Actions available'));
          const span = vh ? vh.querySelector('span') : null;
          return { root: vh ? getComputedStyle(vh).color : null, span: span ? getComputedStyle(span).color : null };
        }"""
    )
    assert dark_vh_color["root"] == "rgb(255, 255, 255)", dark_vh_color
    assert dark_vh_color["span"] != "rgb(0, 0, 0)", dark_vh_color

    run_playground(
        page,
        """
import { mount, View } from "nsh";
import { VisuallyHidden } from "astryx-nsh";
mount(() => (
  <View class="p-4">
    <VisuallyHidden
      id="vh-status"
      role="status"
      data-testid="vh-custom"
      aria-label="Hidden label"
      aria-live="polite"
      data-extra="custom"
    >
      Secret body
    </VisuallyHidden>
    <VisuallyHidden>Plain hidden</VisuallyHidden>
  </View>
));
""",
    )
    attrs = page.evaluate(
        """() => {
          const el = document.querySelector('[data-testid="vh-custom"]');
          const plain = [...document.querySelectorAll('#stage [role=text]')].find(e => (e.getAttribute('aria-label') || '') === 'Plain hidden');
          return {
            exists: !!el,
            id: el?.getAttribute('id'),
            role: el?.getAttribute('role'),
            label: el?.getAttribute('aria-label'),
            live: el?.getAttribute('aria-live'),
            extra: el?.getAttribute('data-extra'),
            plainExists: !!plain,
            plainLive: plain?.getAttribute('aria-live'),
            plainTag: el?.tagName,
          };
        }"""
    )
    assert attrs["exists"], attrs
    assert attrs["id"] == "vh-status" and attrs["role"] == "status", attrs
    assert attrs["label"] == "Hidden label" and attrs["live"] == "polite", attrs
    assert attrs["extra"] == "custom", attrs
    assert attrs["plainExists"] and attrs["plainLive"] != "polite", attrs

    browser.close()
    print("PASSED: wave5b_chat_i18n_layer_theme_parity Chromium E2E")
