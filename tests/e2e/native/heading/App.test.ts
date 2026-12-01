import { expect, test } from "nsh/test";
import { openExample } from "../open-example";

test("heading exposes accessible levels independently of the visual scale", async () => {
  const app = await openExample();
  expect(app.accessibility("role:header[Workspace]")?.level).toBe(1);
  expect(app.accessibility("role:header[Active sessions]")?.level).toBe(3);
  expect(app.spanStyle("text:Active sessions").fontSize).toBe(29);
});
