import { test } from "nsh/test";
import { openExample } from "../../open-example";
import { verifyClamping, verifyComposition, verifyTypography } from "../text.test-flow";

test("Rust Text keeps clamped content accessible and leaves focus to controls", async () => {
  await verifyClamping(await openExample());
});

test("Rust Text applies typography and reacts to theme and weight changes", async () => {
  await verifyTypography(await openExample());
});

test("Rust Text composes inline spans and capsize overrides a multiline clamp", async () => {
  await verifyComposition(await openExample());
});
