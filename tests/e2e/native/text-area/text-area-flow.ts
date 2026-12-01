import { expect } from "nsh/test";
import type { openExample } from "../open-example";

export async function exercise(app: Awaited<ReturnType<typeof openExample>>) {
  const input = "role:textbox[Release notes]";
  await app.type(input, "Hi");
  await app.paste(input, { text: "🇨🇳" });
  await app.waitFor("3/12");
  await app.keyboard.press("return");
  await app.type(input, "OK");
  await app.waitFor("6/12");
  expect(app.value(input)).toBe("Hi🇨🇳\nOK");
}
