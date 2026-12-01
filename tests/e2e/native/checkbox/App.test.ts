import { test } from "nsh/test";
import { openExample } from "../open-example";
import { verifyActions, verifyGuardedStates, verifyKeyboard } from "./checkbox.test-flow";

test("CheckboxInput keyboard, mixed value and focus callbacks", async () => {
  await verifyKeyboard(await openExample());
});
test("CheckboxInput disabled, read-only and loading states", async () => {
  await verifyGuardedStates(await openExample());
});
test("CheckboxInput cancellation, promises, duplicate presses and recovery", async () => {
  await verifyActions(await openExample());
});
