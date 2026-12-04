"""Exercise column and two-axis windowing through the compiled Table example."""
import argparse
import os
import re
from urllib.parse import urljoin

from playwright.sync_api import expect, sync_playwright

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--require-logical-row-metadata", action="store_true",
                    help="require the logical total and the one-based position of each loaded data row")
args = parser.parse_args()

site = os.environ.get("SITE_URL", "http://127.0.0.1:4173/").rstrip("/") + "/"
source = """
import { mount, signal, View } from 'nsh';
import { Button, Table, useTableColumnsVirtualization, useTableRowsVirtualization, useTableStickyColumns } from 'astryx-nsh';
const columns = Array.from({length:40}, (_,i)=>({key:'c'+i,
  width:{type:'pixel' as const, value:80},
  header:i===1 ? <Button label="Sort C1"/> : 'Column '+i}));
const rows = Array.from({length:40}, (_,r)=>Object.fromEntries(
  [['id',r],...columns.map((c,i)=>[c.key,'V'+r+'/'+i])]));
function App() {
  const mode=signal(0);
  const widths=signal(columns);
  const pinned=useTableStickyColumns({startKeys:['c0'],endKeys:['c39']});
  const horizontal=useTableColumnsVirtualization({initialViewportWidth:240});
  const vertical=useTableRowsVirtualization({rowHeight:44,initialViewportHeight:200});
  return <View style={{width:240,height:320}}>
    <Table label="Metrics" columns={widths()} data={rows} idKey="id"
      plugins={mode()>=3 ? {edges:pinned} : undefined}
      virtualization={mode()===4 ? undefined : mode()===1 ? [horizontal,vertical] : mode()===2 ? [horizontal,horizontal] : horizontal}/>
    <Button label="Window both axes" onClick={()=>mode.set(1)}/>
    <Button label="Widen leading column" onClick={()=>
      widths.set(columns.map((c,i)=>i===0?{...c,width:{type:'pixel',value:160}}:c))}/>
    <Button label="Pin both ends" onClick={()=>mode.set(3)}/>
    <Button label="Pin without windowing" onClick={()=>mode.set(4)}/>
    <Button label="Duplicate capability" onClick={()=>mode.set(2)}/>
  </View>;
}
mount(App);
"""

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=os.environ.get("CHROMIUM") or None)
    page = browser.new_page(viewport={"width":1280,"height":850})
    page.goto(urljoin(site,"en/table/"))
    stage = page.locator("#stage")
    expect(stage.get_by_role("table",name="Projects")).to_be_visible(timeout=30000)
    head = stage.get_by_role("button",name="Project",exact=True)
    rows = stage.get_by_role("row")
    head.focus()
    page.keyboard.press("Enter")
    expect(head).to_have_attribute("aria-description","Ascending")
    expect(head).to_be_focused()
    page.keyboard.press("Space")
    expect(head).to_have_attribute("aria-description","Descending")
    expect(rows.nth(1)).to_contain_text("Support")
    expect(head).to_be_focused()
    page.keyboard.press("Enter")
    expect(rows.nth(1)).to_contain_text("Design")
    page.locator("#source").fill(source)
    page.locator("#run").click()
    table = stage.get_by_role("table",name="Metrics")
    expect(table.get_by_text("V0/0",exact=True)).to_be_visible()
    expect(table.get_by_role("columnheader")).to_have_count(5)
    expect(table.get_by_text("V39/0",exact=True)).to_have_count(1)
    opener = table.get_by_role("button",name="Sort C1")
    page.keyboard.press("Tab")
    opener.focus()
    expect(opener).to_be_focused()
    table.get_by_text("V0/0",exact=True).hover()
    page.mouse.wheel(3600,0)
    last = table.get_by_text("V0/39",exact=True)
    expect(last).to_be_visible()
    expect(opener).to_be_focused()
    expect(table.get_by_text("V0/0",exact=True)).to_have_count(0)
    head = table.get_by_role("columnheader").filter(has_text="Column 39")
    expect(head).to_be_visible()
    cell = table.get_by_role("cell").filter(has_text="V0/39")
    assert abs(head.bounding_box()["x"]-cell.bounding_box()["x"]) < 1
    # At 1630px, 30px of column 20 is hidden.
    # Widening column 0 must preserve that exact screen position for column 20.
    viewport = table.locator(".nsh-scroll.nsh-ox")
    viewport.evaluate("el=>el.scrollTo({left:1630})")
    anchor = table.get_by_text("V0/20",exact=True)
    expect(anchor).to_be_visible()
    x = anchor.bounding_box()["x"]
    stage.get_by_role("button",name="Widen leading column").click()
    page.wait_for_function("el=>Math.abs(el.scrollLeft-1710)<1",arg=viewport.element_handle())
    assert abs(anchor.bounding_box()["x"] - x)<1
    stage.get_by_role("button",name="Window both axes").click()
    expect(table.get_by_text("V39/39",exact=True)).to_have_count(0)
    expect(table.get_by_text("V39/0",exact=True)).to_have_count(0)
    table.hover()
    page.mouse.wheel(3600,0)
    expect(last).to_be_visible()
    last.hover()
    page.mouse.wheel(0,7000)
    expect(table.get_by_text("V39/39",exact=True)).to_be_visible()
    expect(table.get_by_text("V0/39",exact=True)).to_have_count(0)
    stage.get_by_role("button",name="Duplicate capability").click()
    expect(table.get_by_role("columnheader")).to_have_count(40)
    expect(table.get_by_text("V39/39",exact=True)).to_have_count(1)
    for mode in ("Pin both ends", "Pin without windowing"):
        stage.get_by_role("button", name=mode).click()
        viewport = table.locator(".nsh-scroll.nsh-ox")
        viewport.evaluate("el=>el.scrollTo({left:800})")
        page.wait_for_function("el=>el.scrollLeft===800",arg=viewport.element_handle())
        for role, first, end in (("columnheader", "Column 0", "Column 39"),
                                 ("cell", "V0/0", "V0/39")):
            leading = table.get_by_role(role).filter(has=page.get_by_text(first, exact=True))
            trailing = table.get_by_role(role).filter(has=page.get_by_text(end, exact=True))
            expect(leading).to_be_in_viewport()
            expect(trailing).to_be_in_viewport()
            x = viewport.bounding_box()["x"]
            width = viewport.bounding_box()["width"]
            assert abs(leading.bounding_box()["x"]-x)<1
            assert abs(trailing.bounding_box()["x"]+trailing.bounding_box()["width"]-x-width)<1
    # Ordinary data tables keep their natural height and join the Tab order
    # only while their columns overflow the available inline space.
    page.locator("#source").fill("""
import { mount, signal, View } from 'nsh';
import { Button, Table } from 'astryx-nsh';
function App() {
  const width = signal(200);
  const columns = ['A', 'B', 'C'].map(key => ({key, width:{type:'pixel' as const,value:100}}));
  return <View style={{width:width()}}>
    <Button label="Before table" onClick={()=>width.set(360)}/>
    <Table label="Quarterly results" data={[{A:'Alpha', B:'Beta', C:'Gamma'}]} columns={columns}/>
    <Button label="After table"/>
  </View>;
}
mount(App);
""")
    page.locator("#run").click()
    before = stage.get_by_role("button", name="Before table")
    after = stage.get_by_role("button", name="After table")
    region = stage.get_by_role("group", name="Quarterly results")
    expect(before).to_be_visible()
    expect(region).to_be_visible(timeout=2000)
    assert region.bounding_box()["height"] >= 80
    assert after.bounding_box()["y"] >= region.bounding_box()["y"] + region.bounding_box()["height"] - 1
    before.focus()
    page.keyboard.press("Tab")
    expect(region).to_be_focused()
    page.keyboard.press("ArrowRight")
    page.wait_for_function("el => el.scrollLeft > 0", arg=region.element_handle(), timeout=2500)
    before.focus()
    page.keyboard.press("Enter")
    page.wait_for_function("el => el.scrollWidth <= el.clientWidth && el.tabIndex < 0", arg=region.element_handle())
    before.focus()
    page.keyboard.press("Tab")
    expect(after).to_be_focused()
    page.locator("#source").fill("""
import { mount, View } from 'nsh';
import { Button, Table, useTableRowsVirtualization } from 'astryx-nsh';
const rows = Array.from({length:80}, (_,id)=>({id, name:'Record '+id}));
mount(()=> <View style={{width:320,height:240}}>
  <Button label="Before results"/>
  <Table label="Tall results" data={rows} columns={[{key:'name'}]} idKey="id"
    virtualization={useTableRowsVirtualization({rowHeight:44,initialViewportHeight:160})}/>
</View>);
""")
    page.locator("#run").click()
    tall = stage.get_by_role("group", name="Tall results")
    expect(tall.get_by_text("Record 0", exact=True)).to_be_visible()
    stage.get_by_role("button", name="Before results").focus()
    page.keyboard.press("Tab")
    expect(tall).to_be_focused(timeout=2000)
    block = tall.locator(".nsh-scroll").first
    page.keyboard.press("PageDown")
    page.wait_for_function("el => el.scrollTop > 80", arg=block.element_handle())
    page.keyboard.press("PageUp")
    page.wait_for_function("el => el.scrollTop < 2", arg=block.element_handle())
    page.keyboard.press("End")
    expect(tall.get_by_text("Record 79", exact=True)).to_be_in_viewport()
    page.keyboard.press("Home")
    expect(tall.get_by_text("Record 0", exact=True)).to_be_in_viewport()
    page.locator("#source").fill("""
import {mount, Text} from "nsh";
import {generateColumns, paginateData, proportional, pixel} from "astryx-nsh";
const row = {id:4}, data = [1,2,,row,5];
const page = paginateData(data,2.5,2.1);
const columns = generateColumns([{items:"🚀".repeat(8), date:new Date(0)}]);
mount(() => <Text>{[page.length, 0 in page, page[1] === row,
  paginateData(data,NaN,Infinity).length, pixel(80).value, proportional().minWidth,
  columns[0].width.minWidth, columns[1].width.minWidth].join("|")}</Text>);
""")
    page.locator("#run").click()
    expect(stage.get_by_text("2|false|true|5|80|120|128|60", exact=True)).to_be_visible()
    page.locator("#source").fill("""
import { mount } from "nsh";
import { Table, useTableRowIndex } from "astryx-nsh";
const data = [{id:"a",name:"Alpha"}, {id:"b",name:"Beta"}, {id:"c",name:"Gamma"}];
const plugin = useTableRowIndex({data, startFrom:11, getRowKey:r=>r.id, label:"Order"});
mount(() => <Table label="Source order" data={[{...data[2]}, {...data[0]}, {id:"d", name:"Delta"}]}
  columns={[{key:"name"}]} plugins={{numbers:plugin}}/>);
""")
    page.locator("#run").click()
    ordered = stage.get_by_role("table", name="Source order")
    expect(ordered.get_by_role("columnheader").first).to_contain_text("Order")
    for name, number in (("Gamma", "13"), ("Alpha", "11"), ("Delta", "")):
        row = ordered.get_by_role("row").filter(has=page.get_by_text(name, exact=True))
        expect(row.get_by_role("cell").first).to_have_text(number)
    page.locator("#source").fill("""
import { mount, signal, View } from "nsh";
import { Button, Table, useTableRowsVirtualization } from "astryx-nsh";
const data = Array.from({length:80},(_,id)=>({id, name:"Row "+id}));
const windowing = useTableRowsVirtualization({rowHeight:44, initialViewportHeight:200});
function App() {
  const meta = signal("none");
  return <View style={{height:260}}>
    <Button label="Specify total" onClick={()=>meta.set("count")}/>
    <Button label="Specify start" onClick={()=>meta.set("start")}/>
    <Button label="Specify both" onClick={()=>meta.set("both")}/>
    <Table label="Loaded rows" idKey="id" columns={[{key:"name"}]} data={data} virtualization={windowing}
      rowCount={meta()==="count" || meta()==="both" ? 1000 : undefined}
      rowIndexStart={meta()==="start" || meta()==="both" ? 201 : undefined}/>
  </View>;
}
mount(App);
""")
    page.locator("#run").click()
    loaded = stage.get_by_role("table", name="Loaded rows")
    expect(loaded.get_by_text("Row 0", exact=True)).to_be_visible()
    expect(loaded.get_by_text("Row 79", exact=True)).to_have_count(0)
    missing_metadata = []
    for action, total, first in (("Specify total", 1000, 1), ("Specify start", -1, 201),
                                 ("Specify both", 1000, 201)):
        stage.get_by_role("button", name=action).click()
        expect(loaded.get_by_role("row")).to_have_count(81)
        expect(loaded.get_by_text("Row 79", exact=True)).to_have_count(1)
        if args.require_logical_row_metadata:
            rows = loaded.get_by_role("row")
            try:
                expect(loaded).to_have_attribute("aria-rowcount", str(total))
                expect(rows.first).not_to_have_attribute("aria-rowindex", re.compile(".*"))
                for offset in range(80):
                    expect(rows.nth(offset + 1)).to_have_attribute("aria-rowindex", str(first + offset))
            except AssertionError:
                actual_count = loaded.get_attribute("aria-rowcount")
                positions = rows.evaluate_all("rows => rows.slice(1).filter(row => row.hasAttribute('aria-rowindex')).length")
                missing_metadata.append(f"{action}: expected total {total} and data rows {first}–{first + 79}, "
                                        f"got total {actual_count!r} and {positions}/80 indices")
    if args.require_logical_row_metadata:
        assert not missing_metadata, "\n".join(missing_metadata)
    page.locator("#source").fill("""
import {mount} from "nsh";
import {Table} from "astryx-nsh";
const values=[{integer:123456789123456789123456789n, infinite:-Infinity, invalid:NaN,
  date:new Date("+010000-01-01T00:00:00Z"), symbol:Symbol("invisible")}];
mount(()=><Table label="Primitive cells" data={values}/>);
""")
    page.locator("#run").click()
    primitive = stage.get_by_role("table", name="Primitive cells")
    for col, expected in enumerate(("123456789123456789123456789", "-Infinity", "NaN", "+010000-01-01T00:00:00.000Z", "")):
        expect(primitive.get_by_role("cell").nth(col)).to_have_text(expected)
    page.locator("#source").fill("""
import {mount,signal,Text,View} from "nsh";
import {Table,useTableSortable} from "astryx-nsh";
const data=[{first:"Blue",last:"Sky",id:1},{first:"Green",last:"Tree",id:2}];
const columns=[{key:"first",header:"First",sortable:{sortKey:"name"}},{key:"last",header:"Last",sortable:true},{key:"id"}];
function App(){
    const sort=signal([]);
    return <View><Table label="Sortable" data={data} columns={columns}
        plugins={{order:useTableSortable({sort:sort(),onSortChange:v=>sort.set(v),isMultiSortEnabled:true})}}/>
      <Text>{"Order "+JSON.stringify(sort().map(s=>s.sortKey+" "+s.direction))}</Text></View>;
}
mount(App);
""")
    page.locator("#run").click()
    sorted_table = stage.get_by_role("table", name="Sortable")
    first = sorted_table.get_by_role("button", name="First", exact=True)
    last_name = sorted_table.get_by_role("button", name="Last", exact=True)
    def order(*entries):
        import json
        expect(stage.get_by_text("Order "+json.dumps(entries,separators=(",",":")), exact=True)).to_be_visible()
    first.click()
    order("name ascending")
    last_name.click(modifiers=["Shift"])
    order("name ascending","last ascending")
    expect(last_name).to_have_attribute("aria-description", "Ascending. Priority 2 of 2")
    first.click(modifiers=["Shift"])
    order("name descending","last ascending")
    first.click(modifiers=["Shift"])
    order("last ascending")
    first.focus()
    page.keyboard.press("Enter")
    order("name ascending")
    expect(first).to_be_focused()
    page.keyboard.press("Space")
    order("name descending")
    first.click(button="right")
    stage.get_by_text("Clear sort",exact=True).click()
    order()
    first.click(button="right")
    expect(stage.get_by_text("Clear sort",exact=True)).to_have_count(0)
    stage.get_by_text("Sort descending",exact=True).click()
    order("name descending")
    last_name.focus()
    page.keyboard.press("Shift+Enter")
    order("name descending", "last ascending")
    page.keyboard.press("Shift+Space")
    order("name descending", "last descending")
    first.click(button="right")
    expect(stage.get_by_role("menuitemcheckbox", name="Sort descending")).to_be_checked()
    stage.get_by_role("menuitem", name="Clear sort").click()
    order("last descending")
    expect(sorted_table.get_by_role("button",name="id",exact=True)).to_have_count(0)
    page.locator("#source").fill("""
import {mount,signal,View} from "nsh";
import {Table,Button,paginateData,useTablePagination} from "astryx-nsh";
const rows=Array.from({length:24},(_,n)=>({id:n+1,title:"Result "+(n+1)}));
function App(){
  const current=signal(1),size=signal(2),variant=signal("pages"),shape=signal("items");
  return <View>
    <View style={{flexDirection:"row",flexWrap:"wrap"}}>
    {["count","compact","dots","none"].map(v=><Button label={v} onClick={()=>variant.set(v)}/>)}
    {["empty","single","cursor"].map(v=><Button label={v} onClick={()=>shape.set(v)}/>)}
    </View>
    <Table label="Results" columns={[{key:"title"}]} data={paginateData(rows,current(),size())}
      plugins={{pager:useTablePagination({page:current(),onPageChange:v=>current.set(v),pageSize:size(),
        onPageSizeChange:v=>size.set(v),pageSizeOptions:[2,4],position:"both",label:"Browse",variant:variant(),
        totalItems:shape()==="items"?24:shape()==="empty"?0:undefined,
        totalPages:shape()==="single"?1:undefined,hasMore:shape()==="cursor"})}}/>
  </View>;
}
mount(App);
""")
    page.locator("#run").click()
    top = stage.get_by_role("navigation", name="Browse (top)")
    bottom = stage.get_by_role("navigation", name="Browse (bottom)")
    table = stage.get_by_role("table", name="Results")
    expect(top).to_be_visible()
    expect(bottom).to_be_visible()
    assert top.bounding_box()["y"] < table.bounding_box()["y"] < bottom.bounding_box()["y"]
    expect(top.get_by_role("button", name="Go to previous page")).to_be_disabled()
    bottom.get_by_role("button", name="Go to page 5", exact=True).click()
    expect(top.get_by_role("button", name="Go to page 5", exact=True)).to_have_attribute("aria-current", "page")
    expect(table.get_by_role("cell").first).to_have_text("Result 9")
    top.get_by_role("button", name="Go to next page").focus()
    page.keyboard.press("Enter")
    expect(table.get_by_role("cell").first).to_have_text("Result 11")
    expect(top.get_by_role("button", name="Go to next page")).to_be_focused()
    stage.get_by_role("button", name="count", exact=True).click()
    expect(bottom.get_by_text("11–12 of 24",exact=True)).to_be_visible()
    bottom.get_by_role("combobox",name="Items per page").click()
    stage.get_by_role("option",name="4",exact=True).click()
    expect(top.get_by_text("1–4 of 24",exact=True)).to_be_visible()
    expect(table.get_by_role("cell")).to_have_count(4)
    stage.get_by_role("button", name="compact", exact=True).click()
    expect(top.get_by_text("Page 1 of 6",exact=True)).to_be_visible()
    stage.get_by_role("button", name="dots", exact=True).click()
    first_dot = bottom.get_by_role("radio",name="Page 1",exact=True)
    expect(first_dot).to_be_checked()
    first_dot.focus()
    page.keyboard.press("ArrowRight")
    expect(top.get_by_role("radio",name="Page 2",exact=True)).to_be_checked()
    expect(table.get_by_role("cell").first).to_have_text("Result 5")
    page.keyboard.press("End")
    expect(bottom.get_by_role("radio",name="Page 6",exact=True)).to_be_checked()
    expect(bottom.get_by_role("radio",name="Page 6",exact=True)).to_be_focused()
    page.keyboard.press("Home")
    expect(bottom.get_by_role("radio",name="Page 1",exact=True)).to_be_checked()
    stage.get_by_role("button", name="none", exact=True).click()
    expect(bottom.get_by_role("radio")).to_have_count(0)
    expect(bottom.get_by_role("button", name="Go to next page")).to_be_visible()
    for shape in ("empty","single"):
        stage.get_by_role("button", name=shape, exact=True).click()
        expect(stage.get_by_role("navigation")).to_have_count(0)
    stage.get_by_role("button", name="cursor", exact=True).click()
    bottom.get_by_role("button", name="Go to next page").click()
    expect(table.get_by_role("cell").first).to_have_text("Result 5")
    browser.close()
    print("Table windowing, pinned columns, keyboard scrolling, controlled sorting, and pagination with page sizes and keyboard-accessible dots passed.")
