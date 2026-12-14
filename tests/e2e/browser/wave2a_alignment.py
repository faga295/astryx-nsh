"""Browser verification for Wave 2-A upstream alignment:
- Avatar / AvatarStatusDot / AvatarGroup (#124, #137)
- Collapsible / CollapsibleGroup (#138)
- CommandPalette (#116, #139)
"""

import os
from urllib.parse import urljoin

from playwright.sync_api import expect, sync_playwright

site = os.environ.get("SITE_URL", "http://127.0.0.1:4173/").rstrip("/") + "/"

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.environ.get("CHROMIUM") or None)
    page = browser.new_page(viewport={"width": 1280, "height": 900})
    stage = page.locator("#stage")

    # 1. Avatar & AvatarStatusDot (#124, #137)
    page.goto(urljoin(site, "en/avatar/"))
    busy_avatar = stage.get_by_role("img", name="Nam Tran, Busy", exact=True)
    expect(busy_avatar).to_be_visible(timeout=30000)
    online_dot = stage.get_by_role("img", name="Online", exact=True)
    busy_dot = stage.get_by_role("img", name="Busy", exact=True)
    expect(online_dot).to_be_visible()
    expect(busy_dot).to_be_visible()

    dot_info = busy_dot.evaluate(
        """el => {
            const r = el.getBoundingClientRect();
            const borderEl = el.querySelector(':scope > .nsh-border');
            const av = el.closest('[aria-label="Nam Tran, Busy"]').getBoundingClientRect();
            const img = el.querySelector('img');
            const svgSrc = img ? decodeURIComponent(img.getAttribute('src') || '') : '';
            return {
                w: Math.round(r.width),
                h: Math.round(r.height),
                border: borderEl ? getComputedStyle(borderEl).borderTopWidth : '0px',
                dotCenterX: r.left + r.width / 2,
                dotCenterY: r.top + r.height / 2,
                avCenterX: av.left + av.width / 2,
                avCenterY: av.top + av.height / 2,
                avRadius: av.width / 2,
                svgSrc,
            };
        }"""
    )
    assert dot_info["w"] == 32 and dot_info["h"] == 32, f"Expected 32x32 xl dot, got {dot_info}"
    assert dot_info["border"] == "4px", f"Expected 4px cutout border, got {dot_info}"
    assert 'viewBox="0 0 24 24"' in dot_info["svgSrc"] and "<line " in dot_info["svgSrc"], f"Missing minus glyph: {dot_info}"
    dist = ((dot_info["dotCenterX"] - dot_info["avCenterX"]) ** 2 + (dot_info["dotCenterY"] - dot_info["avCenterY"]) ** 2) ** 0.5
    assert abs(dist - dot_info["avRadius"]) < 3.0, f"Dot center should sit on circle edge (r={dot_info['avRadius']}), dist={dist}"
    portrait_fit = busy_avatar.evaluate(
        """av => {
            const img = av.querySelector('img');
            return img ? { fit: getComputedStyle(img).objectFit, complete: img.complete, w: img.naturalWidth } : null;
        }"""
    )
    assert portrait_fit and portrait_fit["fit"] == "cover" and portrait_fit["complete"] and portrait_fit["w"] > 0, (
        f"Expected loaded object-fit: cover portrait photo, got {portrait_fit}"
    )

    # 2. AvatarGroup (#124, #137)
    page.goto(urljoin(site, "en/avatar-group/"))
    expect(stage.get_by_role("img", name="2 more")).to_be_visible(timeout=30000)
    group_metrics = stage.evaluate(
        """root => {
            const groups = Array.from(root.querySelectorAll('[role=group]'));
            const firstGroup = groups[0];
            const secondGroup = groups[1];
            const members = Array.from(firstGroup.querySelectorAll('[role=img]')).map(el => el.getBoundingClientRect());
            const member = secondGroup.querySelector('[role=img][aria-label="Alex Daniels"]');
            const overflow = secondGroup.querySelector('[role=img][aria-label="2 more"]');
            return {
                fiveWidth: Math.round(members[members.length - 1].right - members[0].left),
                memberCount: members.length,
                memberW: Math.round(member.getBoundingClientRect().width),
                memberH: Math.round(member.getBoundingClientRect().height),
                overflowW: Math.round(overflow.getBoundingClientRect().width),
                overflowH: Math.round(overflow.getBoundingClientRect().height),
            };
        }"""
    )
    assert group_metrics["memberCount"] == 5, group_metrics
    assert group_metrics["memberW"] == 52 and group_metrics["memberH"] == 52, group_metrics
    assert group_metrics["overflowW"] == 52 and group_metrics["overflowH"] == 52, group_metrics
    assert abs(group_metrics["fiveWidth"] - 212) <= 2, group_metrics

    # 3. Collapsible (#138)
    page.goto(urljoin(site, "en/collapsible/"))
    general_btn = stage.get_by_role("button", name="General")
    expect(general_btn).to_be_visible(timeout=30000)
    expect(general_btn).to_have_attribute("aria-expanded", "false")

    chevron_before = general_btn.evaluate(
        """btn => {
            const cs = getComputedStyle(btn);
            const img = btn.querySelector('img[src^="data:image/svg+xml"]');
            const svgSrc = img ? decodeURIComponent(img.getAttribute('src') || '') : '';
            let animWrap = img ? img.parentElement : null;
            while (animWrap && animWrap !== btn && !getComputedStyle(animWrap).transitionProperty.includes('transform')) {
                animWrap = animWrap.parentElement;
            }
            const animCs = animWrap ? getComputedStyle(animWrap) : null;
            const rect = animWrap ? animWrap.getBoundingClientRect() : null;
            return {
                cursor: cs.cursor,
                svgSrc,
                transitionProperty: animCs ? animCs.transitionProperty : null,
                transitionDuration: animCs ? animCs.transitionDuration : null,
                transform: animCs ? animCs.transform : null,
                w: rect ? Math.round(rect.width) : 0,
                h: rect ? Math.round(rect.height) : 0,
            };
        }"""
    )
    assert chevron_before["cursor"] == "pointer", chevron_before
    assert 'stroke="#6a6a6a"' in chevron_before["svgSrc"], f"Expected secondary icon color #6a6a6a, got {chevron_before}"
    assert "transform" in (chevron_before["transitionProperty"] or ""), chevron_before
    assert chevron_before["transitionDuration"] == "0.125s", chevron_before
    assert chevron_before["w"] == 17 and chevron_before["h"] == 17, chevron_before

    general_btn.click()
    expect(general_btn).to_have_attribute("aria-expanded", "true")
    page.wait_for_timeout(200)
    chevron_after = general_btn.evaluate(
        """btn => {
            const img = btn.querySelector('img[src^="data:image/svg+xml"]');
            let animWrap = img ? img.parentElement : null;
            while (animWrap && animWrap !== btn && !getComputedStyle(animWrap).transitionProperty.includes('transform')) {
                animWrap = animWrap.parentElement;
            }
            return animWrap ? getComputedStyle(animWrap).transform : null;
        }"""
    )
    assert chevron_after != chevron_before["transform"], f"Chevron should rotate on toggle: before={chevron_before['transform']} after={chevron_after}"

    # 4. CommandPalette (#116, #139)
    page.goto(urljoin(site, "en/command-palette/"))
    combo = stage.get_by_role("combobox", name="Search commands")
    expect(combo).to_be_visible(timeout=30000)
    options = stage.get_by_role("option")
    expect(options).to_have_count(5)

    card_info = stage.evaluate(
        """root => {
            const card = root.querySelector('[role=group][aria-label="Command palette"]');
            const cs = getComputedStyle(card);
            const r = card.getBoundingClientRect();
            const cardBorder = card.querySelector(':scope > .nsh-border');
            const borders = Array.from(card.querySelectorAll('.nsh-border')).map(b => ({
                top: getComputedStyle(b).borderTopWidth,
                bottom: getComputedStyle(b).borderBottomWidth,
                w: Math.round(b.getBoundingClientRect().width),
                h: Math.round(b.getBoundingClientRect().height),
            }));
            const opts = Array.from(root.querySelectorAll('[role=option]'));
            const focusableOpts = opts.filter(el => el.tabIndex >= 0).length;
            const firstOptRadius = getComputedStyle(opts[0]).borderTopLeftRadius;
            const firstOptCursor = getComputedStyle(opts[0]).cursor;
            const inpRect = root.querySelector('input').getBoundingClientRect();
            return {
                w: Math.round(r.width),
                bg: cs.backgroundColor,
                radius: cs.borderTopLeftRadius,
                border: cardBorder ? getComputedStyle(cardBorder).borderTopWidth : '0px',
                shadow: cs.boxShadow,
                focusableOpts,
                firstOptRadius,
                firstOptCursor,
                hasHeaderDivider: borders.some(b => b.w >= 630 && b.top === '0px' && b.bottom === '1px'),
                hasFooterDivider: borders.some(b => b.w >= 630 && b.top === '1px' && b.bottom === '0px'),
                inputHeight: Math.round(inpRect.height),
                inputTopOffset: Math.round(inpRect.top - r.top),
            };
        }"""
    )
    assert card_info["w"] == 640, f"Expected 640px inline card, got {card_info}"
    assert card_info["bg"] == "rgb(255, 255, 255)", card_info
    assert card_info["radius"] == "12px", card_info
    assert card_info["border"] == "1px", card_info
    assert card_info["shadow"] != "none", card_info
    assert card_info["focusableOpts"] == 0, f"Options must not be focusable: {card_info}"
    assert card_info["firstOptRadius"] == "6px", card_info
    assert card_info["firstOptCursor"] == "pointer", card_info
    assert card_info["hasHeaderDivider"] and card_info["hasFooterDivider"], card_info
    assert card_info["inputHeight"] == 24 and card_info["inputTopOffset"] == 13, card_info

    # Keyboard nav: ArrowDown moves highlight, Tab leaves input cleanly without landing on an option.
    combo.click()
    combo.press("ArrowDown")
    first_id = options.nth(0).get_attribute("id")
    expect(combo).to_have_attribute("aria-activedescendant", first_id)
    combo.press("ArrowDown")
    second_id = options.nth(1).get_attribute("id")
    expect(combo).to_have_attribute("aria-activedescendant", second_id)
    combo.press("Tab")
    focused_role = page.evaluate("() => document.activeElement?.getAttribute('role') || document.activeElement?.tagName")
    assert focused_role != "option", f"Tab must never land on an option, landed on {focused_role}"

    # Re-focus input -> keyboard nav still works -> Escape clears inline list cleanly.
    combo.click()
    combo.press("ArrowDown")
    expect(combo).to_have_attribute("aria-activedescendant", first_id)
    combo.press("Escape")
    expect(stage.get_by_text("Type to search")).to_be_visible()
    expect(options).to_have_count(0)

    # Typing resumes search immediately, and clicking an option clears back cleanly.
    combo.fill("dash")
    expect(stage.get_by_role("option", name="Dashboard")).to_be_visible()
    stage.get_by_role("option", name="Dashboard").click()
    expect(stage.get_by_text("Type to search")).to_be_visible()
    expect(options).to_have_count(0)

    browser.close()
    print("wave2a browser alignment passed (Avatar, AvatarGroup, Collapsible, CommandPalette)")
