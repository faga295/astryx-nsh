import { expect } from "nsh/test";
import { openExample } from "../open-example";

export async function scrollToLastWeek() {
  const app = await openExample();
  const table = "role:table[Projects]";
  await app.waitFor("Week 1");
  expect(app.shows("Week 26")).toBe(false);
  await app.scroll(table, 2600);
  await app.waitFor("Week 26");
  await app.waitFor("52");
  await app.waitFor("Design");
  expect(app.shows("Week 1")).toBe(false);
  await app.scroll(table, -2600);
  await app.waitFor("Week 1");
}
