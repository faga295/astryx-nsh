import { expect, open, test } from "nsh/test";

const fixture = "./fixtures/InputGroupContext.tsx";

test("InputGroup preserves caller IDs and updates useInputGroup() reactively", async () => {
  const app = await open(fixture, { platform: "macos", width: 520, height: 420 });
  await app.waitFor("CTX:true|custom-label-1|custom-desc-1 custom-status-1");
  expect(app.shows("CTX:true|custom-label-1|custom-desc-1 custom-status-1")).toBe(true);

  await app.press("role:button[UpdateGroupIDs]");
  await app.waitFor("CTX:true|custom-label-2|custom-desc-2 custom-status-2");
  expect(app.shows("CTX:true|custom-label-2|custom-desc-2 custom-status-2")).toBe(true);
});
