"""Replace a suggestion source during an open, closed or pending search."""
import argparse
import re
from pathlib import Path

from playwright.sync_api import expect
from helpers.editor_sample import editor_sample
from helpers.installed_sample import installed_sample

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--browser", choices=["chromium", "webkit"], default="chromium")
parser.add_argument("--editor", action="store_true")
args = parser.parse_args()
fixture = Path(__file__).resolve().parents[1] / "fixtures/SearchSourceSwap.tsx"
sample = (editor_sample(fixture.read_text(), args.browser, "typeahead") if args.editor
          else installed_sample(fixture, browser_name=args.browser, locale="en-US", package_modules=True))

with sample as page:
    options = page.get_by_role("option")
    trace = page.get_by_role("group", name=re.compile("^Reads "))
    reads = []

    def verify_reads(*more):
        reads.extend(more)
        expect(trace).to_have_attribute("aria-label", "Reads " + " / ".join(reads))

    def act(label):
        page.mouse.move(0, 0)
        page.get_by_text(label, exact=True).hover()

    def switch(name):
        act("Use " + name)
        expect(page.get_by_text("Provider " + name, exact=True)).to_be_visible()

    def active(field, label):
        option = page.get_by_role("option", name=label, exact=True)
        expect(field).to_have_attribute("aria-activedescendant", option.get_attribute("id"))

    field = page.get_by_role("combobox", name="Lookup")
    field.focus()
    expect(options).to_have_text(["A first", "A second"])
    verify_reads("A focus")
    field.press("End")
    active(field, "A second")
    switch("B")
    expect(options).to_have_text(["A first", "A second"])
    active(field, "A second")
    verify_reads()
    field.press("Escape")
    field.click()
    expect(options).to_have_text(["B first", "B second"])
    verify_reads("B focus")

    field.fill("stream")
    expect(options).to_have_text(["B partial", "B more"])
    verify_reads("B stream")
    field.press("End")
    switch("A")
    active(field, "B more")
    expect(field.locator("..")).not_to_have_attribute("aria-busy", "true")
    act("Deliver old answer")
    expect(page.get_by_text("Delivered B stream", exact=True)).to_be_visible()
    expect(options).to_have_text(["B partial", "B more"])
    verify_reads()
    field.press("Escape")
    field.click()
    expect(options).to_have_count(0)
    verify_reads()
    field.press("ArrowDown")
    expect(options).to_have_text(["A partial", "A more"])
    verify_reads("A stream")
    field.fill("empty")
    expect(options).to_have_text(["No results found"])
    verify_reads("A empty")
    switch("B")
    expect(options).to_have_text(["No results found"])
    verify_reads()
    field.press("Escape")

    person = page.get_by_role("combobox", name="Person")
    person.fill("pending")
    expect(person.locator("..")).to_have_attribute("aria-busy", "true")
    verify_reads("B pending")
    switch("A")
    expect(person.locator("..")).not_to_have_attribute("aria-busy", "true")
    act("Deliver old answer")
    expect(page.get_by_text("Delivered B pending", exact=True)).to_be_visible()
    expect(options).to_have_count(0)
    verify_reads()
    person.fill("new")
    expect(options).to_have_text(["A new"])
    verify_reads("A new")
    person.press("Escape")

    tags = page.get_by_role("combobox", name="Members")
    tags.focus()
    expect(options).to_have_text(["A first", "A second"])
    verify_reads("A focus")
    tags.press("End")
    switch("B")
    active(tags, "A second")
    verify_reads()
    act("Select first with A")
    expect(options).to_have_text(["A second"])
    verify_reads("A focus")
    switch("B")
    switch("A")
    tags.press("Escape")
    tags.press("ArrowDown")
    expect(options).to_have_text(["A second"])
    verify_reads("A focus")
print("Source-only replacement preserves rows and highlight, drops old batches and final replies, and reads the new source on the next eligible request.")
