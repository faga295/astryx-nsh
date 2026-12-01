import { expect, test } from "nsh/test";
import { openExample } from "../open-example";

test("visually-hidden preserves the accessible message in a clipped box", async () => {
  const app = await openExample();
  expect(app.accessibility("id:context")?.name).toBe("All checks passed");
  expect(app.layout("id:context")?.width).toBe(1);
  expect(app.layout("id:context")?.height).toBe(1);
});
