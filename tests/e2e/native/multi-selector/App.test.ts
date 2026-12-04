import { expect, open, test } from "nsh/test";

test("the multi-selector handle uses the same panel and disabled state as its trigger", async () => {
  const app = await open("../../handle", { locale: "en" });
  await app.press("role:button[Open labels]");
  await app.waitFor("role:listbox[Labels]");
  await app.waitFor("text:Panel opened");
  await app.waitFor("text:Reported open");
  await app.press("role:option[Docs]");
  await app.waitFor("text:Panel closed");
  await app.waitFor("text:Reported closed");
  await app.press("role:button[Toggle labels]");
  await app.waitFor("role:listbox[Labels]");
  await app.press("role:button[Toggle disabled]");
  await app.waitFor("text:Panel closed");
  await app.press("role:button[Open labels]");
  expect(app.shows("role:listbox[Labels]")).toBe(false);
});

test("the supplied control opens the selector, receives focus back and exposes read-only state", async () => {
  const app = await open("../../handle", { locale: "en" });
  const trigger = "role:button[Choose labels]";
  await app.waitFor(trigger);
  expect(app.shows("role:combobox[Labels]")).toBe(false);
  await app.press(trigger);
  await app.waitFor("role:listbox[Labels]");
  await app.waitFor("role:textbox[Search]");
  await app.keyboard.press("escape");
  await app.waitFor("text:Panel closed");
  await app.keyboard.press("space");
  await app.waitFor("role:listbox[Labels]");
  await app.keyboard.press("escape");
  await app.waitFor("text:Panel closed");
  await app.press("role:button[Toggle read-only]");
  await app.waitFor("role:button[Read-only labels]");
  await app.press("role:button[Read-only labels]");
  expect(app.shows("role:listbox[Labels]")).toBe(false);
});
