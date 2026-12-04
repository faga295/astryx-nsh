"""Exercise PowerSearch's custom filter tokens, accessible trigger and trailing action."""
import argparse
from pathlib import Path
from playwright.sync_api import expect
from helpers.editor_sample import editor_sample
from helpers.installed_sample import installed_sample

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--browser", choices=["chromium", "webkit"], default="chromium")
parser.add_argument("--editor", action="store_true")
args = parser.parse_args()
fixture = Path(__file__).resolve().parents[1] / "fixtures/PowerSearchTokens.tsx"
sample = (editor_sample(fixture.read_text(), args.browser, "power-search") if args.editor
          else installed_sample(fixture, browser_name=args.browser, locale="en-US", package_modules=True))
with sample as page:
    def button(label):
        return page.get_by_role("button", name=label, exact=True)

    def visible(label):
        return page.get_by_text(label, exact=True)

    trigger = button("Projects Scope Display one Display two Display three")
    action = button("Save view")
    dialog = page.get_by_role("dialog", name="Filters", exact=True)
    expect(trigger).to_be_visible()
    for label in ("Display one", "Display two", "Display three"):
        expect(visible(label)).to_be_visible()
        expect(trigger.get_by_text(label, exact=True)).to_have_count(0)
    expect(trigger.get_by_role("button", name="Save view")).to_have_count(0)
    trigger.focus()
    page.keyboard.press("Tab")
    expect(action).to_be_focused()
    page.keyboard.press("Tab")
    tip = button("Check filters")
    expect(tip).to_be_focused()
    expect(visible("Field visits 1 / 0")).to_be_visible()
    tip.click()
    expect(dialog).to_have_count(0)
    action.focus()
    page.keyboard.press("Enter")
    expect(visible("1 result")).to_be_visible()
    expect(action).to_be_focused()
    expect(dialog).to_have_count(0)
    count_box = visible("1 result").bounding_box()
    action_box = action.bounding_box()
    assert count_box["x"] + count_box["width"] <= action_box["x"] + 1
    assert action_box["y"] <= count_box["y"] + count_box["height"] / 2 <= action_box["y"] + action_box["height"]
    visible("Display two").click()
    expect(dialog).to_be_visible()
    button("Done").click()
    expect(trigger).to_be_focused()
    button("Toggle disabled").click()
    disabled = button("Projects Scope Disabled one Disabled two Disabled three")
    expect(disabled).to_be_disabled()
    visible("Disabled two").click(force=True)
    expect(dialog).to_have_count(0)
    button("Toggle disabled").click()
    expect(trigger).to_be_visible()

    button("Switch presentation").click()
    expect(page.get_by_role("combobox", name="Projects")).to_be_visible()
    expect(visible("Scope")).to_be_visible()
    expect(tip).to_be_visible()
    expect(visible("Display one")).to_be_visible()
    for label in ("Editable two", "Editable three"):
        expect(visible(label)).to_be_visible()
    action.click()
    expect(visible("2 results")).to_be_visible()
    button("Toggle read only").click()
    for label in ("Display one", "Display two", "Display three"):
        expect(visible(label)).to_be_visible()
    button("Switch presentation").click()
    expect(trigger).to_be_visible()
    action.click()
    expect(visible("3 results")).to_be_visible()
    expect(dialog).to_have_count(0)
    button("Change field action").click()
    expect(action).to_have_count(0)
    alternate = button("Save a copy")
    alternate.focus()
    page.keyboard.press("Enter")
    expect(visible("13 results")).to_be_visible()
    expect(alternate).to_be_focused()
print("PowerSearch shows all three custom tokens, supplies the right actions, names the trigger and keeps the trailing action independent across presentation changes.")
