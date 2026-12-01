import { expect, test } from "nsh/test";
import { openExample } from "../open-example";

test("code applies monospace and the Neutral foreground", async () => {
  const app = await openExample();
  expect(app.spanStyle("text:cargo test").fontFamily).toBe("monospace");
  expect(app.spanStyle("text:cargo test").fontSize).toBe(14);
  expect(app.texts().join(" ")).toContain("src/lib.rs");
  await app.setColorScheme("light");
  expect(app.spanStyle("text:Cargo.toml").color).toBe("#474747ff");
});
