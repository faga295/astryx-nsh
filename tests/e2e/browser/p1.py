"""Exercise the P1 examples through the published WASM playground."""
import os
from urllib.parse import urljoin

from playwright.sync_api import expect, sync_playwright

site = os.environ.get("SITE_URL", "http://127.0.0.1:4173/").rstrip("/") + "/"

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.environ.get("CHROMIUM") or None)
    page = browser.new_page(viewport={"width": 1280, "height": 850})
    stage = page.locator("#stage")

    page.goto(urljoin(site, "en/switch/"))
    switch = stage.get_by_role("switch", name="Sync changes")
    expect(switch).to_be_visible(timeout=30000)
    switch.focus()
    page.keyboard.press("Space")
    expect(switch).to_have_attribute("aria-checked", "true")
    switch.click()
    expect(switch).to_have_attribute("aria-checked", "false")

    page.goto(urljoin(site, "en/segmented-control/"))
    initial = stage.get_by_role("radio", name="List", exact=True)
    grid = stage.get_by_role("radio", name="Grid", exact=True)
    expect(initial).to_be_checked(timeout=30000)
    initial.focus()
    page.keyboard.press("ArrowRight")
    expect(grid).to_be_checked()
    expect(initial).not_to_be_checked()

    page.goto(urljoin(site, "en/collapsible/"))
    trigger = stage.get_by_role("button", name="Build details")
    expect(trigger).to_be_visible(timeout=30000)
    trigger.focus()
    page.keyboard.press("Enter")
    expect(trigger).to_have_attribute("aria-expanded", "true")
    expect(stage.get_by_text("Last build took 12 seconds.")).to_be_visible()
    page.keyboard.press("Space")
    expect(trigger).to_have_attribute("aria-expanded", "false")
    expect(stage.get_by_text("Last build took 12 seconds.")).to_be_hidden()

    page.goto(urljoin(site, "en/command-palette/"))
    expect(stage.get_by_role("option", name="Open")).to_be_visible(timeout=30000)
    commands = stage.get_by_role("combobox", name="Search commands")
    commands.press("ArrowDown")
    commands.press("ArrowDown")
    commands.press("Enter")
    expect(stage).to_contain_text("Ran Save")

    page.goto(urljoin(site, "en/power-search/"))
    field = stage.get_by_role("combobox", name="Search projects")
    expect(field).to_be_visible(timeout=30000)
    field.fill("Name")
    expect(stage.get_by_role("option", name="Name", exact=True)).to_be_visible()
    field.press("Enter")
    value = stage.get_by_role("textbox", name="Value", exact=True)
    expect(value).to_be_visible()
    value.fill("alpha")
    stage.get_by_role("button", name="Apply", exact=True).click()
    token = stage.get_by_role("button", name="Name: contains alpha", exact=True)
    expect(token).to_be_visible()
    stage.get_by_role("button", name="Clear all", exact=True).click()
    expect(token).to_have_count(0)
    page.locator("#source").fill("""
import { mount, signal, Text, View } from "nsh";
import { Button, PowerSearch, SideNav, Typeahead } from "astryx-nsh";
const search = {current:null}, filters = {current:null}, nav = {current:null};
const source = {entries:[{id:'a',label:'Available option'}], bootstrap(){return this.entries}, search:()=>[]};
function App(){
  const mounted=signal(true), detached=signal(false), last=signal('Ready');
  return <View>
    <Typeahead label="Pick" value={null} handleRef={search} searchSource={source} hasEntriesOnFocus />
    {mounted() && <PowerSearch handleRef={handle => { filters.current=handle; detached.set(handle === null); }} label="Filters" filters={[]}
      config={{name:"demo", fields:[]}} onFocus={()=>last.set('Focus received')} onBlur={()=>last.set('Blur received')}/>}
    <Button label="Show options" onClick={()=>search.current.open()}/>
    <Button label="Hide options" onClick={()=>search.current.close()}/>
    <Button label="Focus filters" onClick={()=>filters.current.focusTypeahead()}/>
    <Button label="Unmount" onClick={()=>mounted.set(false)}/>
    <Button label="Inspect" onClick={()=>last.set(filters.current === null ? 'Detached' : 'Attached')}/>
    <View style={{height:32}}><SideNav handleRef={nav} collapsible={{hasButton:false}}><Text>Navigation</Text></SideNav></View>
    <Button label="Toggle via ref" onClick={()=>nav.current.getCollapseState().toggle()}/>
    <Button label="Read collapse" onClick={()=>last.set(nav.current.getCollapseState().isCollapsed ? 'Collapsed' : 'Expanded')}/>
    <Text>{last()}</Text>
    <Text>{detached() ? "Power unmounted" : "Power mounted"}</Text>
  </View>
}
mount(App);
""")
    page.locator("#run").click()
    stage.get_by_role("button", name="Show options").click()
    expect(stage.get_by_role("option", name="Available option")).to_be_visible()
    stage.get_by_role("button", name="Hide options").click()
    expect(stage.get_by_role("option", name="Available option")).to_have_count(0)
    stage.get_by_role("button", name="Focus filters").click()
    expect(stage.get_by_role("combobox", name="Filters")).to_be_focused()
    expect(stage.get_by_text("Focus received", exact=True)).to_be_visible()
    stage.get_by_role("button", name="Inspect").focus()
    expect(stage.get_by_text("Blur received", exact=True)).to_be_visible()
    stage.get_by_role("button", name="Unmount").click()
    expect(stage.get_by_text("Power unmounted", exact=True)).to_be_visible()
    stage.get_by_role("button", name="Inspect").click()
    expect(stage.get_by_text("Detached", exact=True)).to_be_visible()
    stage.get_by_role("button", name="Toggle via ref").click()
    stage.get_by_role("button", name="Read collapse").click()
    expect(stage.get_by_text("Collapsed", exact=True)).to_be_visible()
    page.locator("#source").fill("""
import { mount, signal, Text, View } from "nsh";
import { Button, PowerSearch } from "astryx-nsh";
const config = {name:"demo",fields:[
  {key:"name",label:"Name",operators:[{key:"eq",label:"is",value:{type:"string"}}]},
  {key:"group",label:"Group",operators:[{key:"all",label:"all",value:{type:"nested"}}]}]};
const leaf = {field:"name",operator:"eq",value:{type:"string",value:"old"}};
const components = {string:{
  Token:({filter,onClick})=><Button label={"Edit "+filter.value.value} onClick={onClick}/>,
  Editor:({filter,onSave})=><Button label="Save custom" onClick={()=>onSave({...filter,value:{type:"string",value:"new"}})}/> }};
function App(){
  const filters=signal([leaf,{field:"group",operator:"all",value:{type:"nested",value:[leaf]}}]);
  return <View><PowerSearch config={config} filters={filters()} components={components} onChange={f=>filters.set(f)}/>
    <Text>{filters()[1].value.value.map(f=>f.value.value).join(" / ")}</Text></View>;
}
mount(App);
""")
    page.locator("#run").click()
    stage.get_by_role("button", name="Edit old", exact=True).click()
    stage.get_by_role("dialog").get_by_role("button", name="Save custom", exact=True).click()
    expect(stage.get_by_role("button", name="Edit new", exact=True)).to_be_visible()
    stage.get_by_role("button", name="Group: all 1 filter", exact=True).click()
    stage.get_by_role("button", name="+ Add filter").click()
    values = stage.get_by_role("textbox", name="Value", exact=True)
    expect(values).to_have_count(2)
    apply = stage.get_by_role("button", name="Apply", exact=True)
    expect(apply).to_be_disabled()
    values.nth(1).fill("second")
    apply.click()
    expect(stage.get_by_text("old / second", exact=True)).to_be_visible()
    stage.get_by_role("button", name="Group: all 2 filters", exact=True).click()
    stage.get_by_role("button", name="Remove filter").first.click()
    apply.click()
    expect(stage.get_by_text("second", exact=True)).to_be_visible()
    page.locator("#source").fill("""
import {mount, signal, Text, View} from "nsh";
import {PowerSearch} from "astryx-nsh";
const bob={id:"b",label:"Bob",auxiliaryData:{photo:"bob.jpg"}};
const value={type:"entity_list",searchSource:{entries:[bob],bootstrap(){return this.entries},search(){return this.entries}},
  renderItem:item=><Text>{"Pick "+item.label}</Text>};
const config={name:"people",fields:[{key:"user",label:"Owner",operators:[{key:"in",label:"in",value}]}]};
function App() {
  const filters=signal([{field:"user",operator:"in",value:{type:"entity_list",value:[{id:"a",label:"Ann",photo:"ann.jpg"}]}}]);
  return <View><PowerSearch config={config} filters={filters()} onChange={items=>filters.set(items)}/>
    <Text>{filters()[0].value.value.map(item=>item.photo).join("/")}</Text></View>;
}
mount(App);
""")
    page.locator("#run").click()
    stage.get_by_role("button", name="Owner: in Ann", exact=True).click()
    stage.get_by_role("combobox", name="Values", exact=True).fill("Bo")
    expect(stage.get_by_text("Pick Bob", exact=True)).to_be_visible()
    stage.get_by_role("option", name="Bob", exact=True).click()
    stage.get_by_role("button", name="Apply", exact=True).click()
    expect(stage.get_by_text("ann.jpg/bob.jpg", exact=True)).to_be_visible()
    # Use a fresh page for the independent table fixture. Closing a native
    # overlay releases its browser history entry asynchronously.
    page.close()
    page = browser.new_page(viewport={"width": 1280, "height": 850})
    stage = page.locator("#stage")
    page.goto(urljoin(site, "en/table/"))
    expect(stage.get_by_role("table", name="Projects")).to_be_visible(timeout=30000)
    page.locator("#source").fill("""
import { mount, signal, View } from "nsh";
import { Button, Table, useTableRowsVirtualization } from "astryx-nsh";
const records = Array.from({length: 160}, (_,i) => ({id:i, label:"Project "+i}));
const geometry = useTableRowsVirtualization({rowHeight:44, initialViewportHeight:220});
function App() {
  const data = signal(records);
  return <View style={{height:290}}>
    <Table label="Virtual projects" data={data()} columns={[{key:"label"}]}
      idKey={item => Number(item.id)} virtualization={geometry} />
    <Button label="Show duplicate keys" onClick={() => data.set(records.map(r => ({...r,id:0})))} />
  </View>;
}
mount(App);
""")
    page.locator("#run").click()
    table = stage.get_by_role("table", name="Virtual projects")
    expect(table.get_by_text("Project 0", exact=True)).to_be_visible()
    last = table.get_by_text("Project 159", exact=True)
    expect(last).to_have_count(0)
    stage.get_by_role("button", name="Show duplicate keys").click()
    expect(last).to_have_count(1)
    browser.close()
    print("WASM switch, segments, disclosure, keyboard commands, editable filters and virtual table fallback passed")
