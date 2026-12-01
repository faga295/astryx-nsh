import { expect } from "nsh/test";
import type { openExample } from "../open-example";

export async function exercise(app: Awaited<ReturnType<typeof openExample>>) {
  const input = "role:search[Search projects]";
  await app.compose(input, "ni");
  expect(app.texts()).toContain("Query: ");
  await app.compose(input, "");
  await app.type(input, "你");
  await app.waitFor("Query: 你");
  await app.keyboard.press("return");
  await app.waitFor("Submitted: 你");
  await app.press("role:button[Clear Search projects]");
  await app.waitUntil(() => app.value(input) === "");
}
