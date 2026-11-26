import { test } from "nsh/test";
import { openExample } from "../open-example";
import { verifyClamping, verifyTypography } from "./text.test-flow";

test("TSX Text keeps clamped content accessible and leaves focus to controls", async () => {
  await verifyClamping(await openExample());
});

test("TSX Text applies typography and reacts to theme and weight changes", async () => {
  await verifyTypography(await openExample());
});
