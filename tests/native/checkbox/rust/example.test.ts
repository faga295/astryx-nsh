import { test } from "nsh/test";
import { openExample } from "../../open-example";
import { verifyActions, verifyGuardedStates, verifyKeyboard } from "../checkbox.test-flow";

test("Rust CheckboxInput keyboard, mixed value and focus callbacks", async () => {
  await verifyKeyboard(await openExample());
});
test("Rust CheckboxInput disabled, read-only and loading states", async () => {
  await verifyGuardedStates(await openExample());
});
test("Rust CheckboxInput cancellation, futures, duplicate presses and recovery", async () => {
  await verifyActions(await openExample());
});
