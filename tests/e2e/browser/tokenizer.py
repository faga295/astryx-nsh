"""Check token overflow, keyboard focus and layout in the compiled WASM example."""
import os
import re
from urllib.parse import urljoin

from playwright.sync_api import expect, sync_playwright

site = os.environ.get("SITE_URL", "http://127.0.0.1:4173/").rstrip("/") + "/"
source = """
import { mount, signal, Text, View } from "nsh";
import { TextInput, Tokenizer } from "astryx-nsh";
const entries = Array.from({length: 8}, (_, i) => ({id:String(i), label:"Team "+i}));
mount(() => {
 const focusCount = signal(0), blurCount = signal(0);
 return <View style={{width:230}}>
  <Tokenizer label="Project tags" value={entries} onFocus={() => focusCount.set(focusCount()+1)} onBlur={() => blurCount.set(blurCount()+1)} tokenOverflowBehavior="MODE"
    searchSource={{bootstrap:()=>[], search:()=>[]}}
    renderToken={item => <View style={{width:75,height:32}}><Text>{item.label}</Text></View>} />
  <TextInput label="After tags"/>
  <Text>{"Focus "+focusCount()+" blur "+blurCount()}</Text>
</View>; });
"""

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.environ.get("CHROMIUM") or None)
    page = browser.new_page(viewport={"width": 1280, "height": 850})
    page.goto(urljoin(site, "en/tokenizer/"))
    stage = page.locator("#stage")
    initial = stage.get_by_role("group", name="Tags")
    expect(initial).to_be_visible(timeout=30000)
    initial.click(position={"x": 2, "y": 2})
    choice = stage.get_by_role("option", name="Operations")
    expect(choice).to_be_visible()
    field = stage.get_by_role("combobox", name="Tags")
    choice.hover()
    expect(field).to_have_attribute("aria-activedescendant", choice.get_attribute("id"))
    expect(choice).not_to_have_attribute("aria-selected", "true")
    field.press("Enter")
    expect(stage.get_by_role("button", name="Remove Operations")).to_be_visible()
    for mode in ["unfocusedInline", "unfocusedLayer"]:
        page.locator("#source").fill(source.replace("MODE", mode))
        page.locator("#run").click()
        field = stage.get_by_role("combobox", name="Project tags")
        outside = stage.get_by_role("textbox", name="After tags")
        trigger = stage.get_by_role("group", name="Project tags") if mode == "unfocusedLayer" else field
        expect(trigger).to_be_visible()
        # The hidden measuring copy contains all eight tokens. The visible count
        # excludes at least one token that fits in the available width.
        count = stage.get_by_text(re.compile(r"^\+[1-7] more$"))
        expect(count).to_be_visible()
        closed = outside.bounding_box()["y"]
        outside.focus()
        page.keyboard.press("Shift+Tab")
        expect(field).to_be_focused()
        expect(stage.get_by_text("Focus 1 blur 0", exact=True)).to_be_visible()
        field.fill("test")
        expect(field).to_have_value("test")
        expect(count).to_have_count(0)
        expect(stage.get_by_text("Team 7", exact=True)).to_be_visible()
        expanded = outside.bounding_box()["y"]
        if mode == "unfocusedInline":
            assert expanded > closed + 32, (mode, expanded, closed)
        else:
            assert abs(expanded - closed) < 1, (mode, expanded, closed)
        outside.focus()
        expect(count).to_be_visible()
        expect(stage.get_by_text("Focus 1 blur 1", exact=True)).to_be_visible()
        assert abs(outside.bounding_box()["y"] - closed) < 1
    page.locator("#source").fill(source.replace("MODE", "unfocusedLayer").replace(
        'label="Project tags"', 'label="Project tags" isDisabled disabledMessage="Read only"'
    ))
    page.locator("#run").click()
    placeholder = stage.get_by_role("group", name="Project tags")
    expect(placeholder).to_be_disabled()
    expect(placeholder).to_have_attribute("aria-description", "Read only")
    stage.get_by_role("textbox", name="After tags").focus()
    page.keyboard.press("Shift+Tab")
    expect(placeholder).to_be_focused()
    page.keyboard.press("Enter")
    expect(stage.get_by_role("combobox", name="Project tags")).to_have_count(0)
    page.goto(urljoin(site, "en/typeahead/"))
    field = stage.get_by_role("combobox", name="Project")
    expect(field).to_be_visible(timeout=30000)
    field.focus()
    second = stage.get_by_role("option", name="Editor")
    second.hover()
    expect(field).to_have_attribute("aria-activedescendant", second.get_attribute("id"))
    expect(second).not_to_have_attribute("aria-selected", "true")
    field.press("Enter")
    stage.get_by_role("button", name="Editor", exact=True).click()
    expect(second).to_have_attribute("aria-selected", "true")
    for component in ("Typeahead", "Tokenizer"):
        page.locator("#source").fill("""
import {mount} from "nsh";
import {COMPONENT} from "astryx-nsh";
const rows=Array.from({length:24}, (_,i)=>({id:String(i),label:"Option "+i}));
mount(()=><COMPONENT label="Long list" value={VALUE} hasEntriesOnFocus maxMenuItems={24}
    searchSource={{bootstrap:()=>rows,search:()=>rows}}/>);
""".replace("COMPONENT", component).replace("VALUE", "null" if component == "Typeahead" else "[]"))
        page.locator("#run").click()
        field = stage.get_by_role("combobox", name="Long list")
        field.focus()
        menu = stage.get_by_role("listbox", name="Long list")
        last = menu.get_by_role("option", name="Option 23", exact=True)
        expect(last).to_be_attached()
        field.press("ArrowUp")
        expect(last).to_have_attribute("id", re.compile(".+"))
        expect(field).to_have_attribute("aria-activedescendant", last.get_attribute("id"))
        expect(last).to_be_in_viewport(ratio=0.99)
        field.press("ArrowDown")
        expect(menu.get_by_role("option", name="Option 0", exact=True)).to_be_in_viewport(ratio=0.99)
        expect(field).to_be_focused()
    page.locator("#source").fill("""
import {mount,signal,Text,View} from "nsh";
import {Typeahead} from "astryx-nsh";
const rows=[{id:"a",label:"Alpha"},{id:"b",label:"Beta"}];
mount(()=>{
  const count=signal(0);
  return <View><Typeahead label="Veto" value={null} hasEntriesOnFocus
    searchSource={{bootstrap:()=>rows, search:()=>rows}}
    onKeyDown={event=>{ if(event.key==="ArrowDown"){event.preventDefault(); count.set(count()+1);} }}/>
    <Text>{"Veto count "+count()}</Text></View>;
});
""")
    page.locator("#run").click()
    field = stage.get_by_role("combobox", name="Veto")
    field.focus()
    alpha = stage.get_by_role("option", name="Alpha")
    expect(alpha).to_have_attribute("id", re.compile(".+"))
    field.press("ArrowDown")
    expect(stage.get_by_text("Veto count 1", exact=True)).to_be_visible()
    expect(field).to_have_attribute("aria-activedescendant", alpha.get_attribute("id"))
    browser.close()
    print("Token overflow, pointer and keyboard navigation, and committed option selection passed.")
