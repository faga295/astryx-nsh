import { test } from "nsh/test";
import { openExample } from "../../open-example";
import { verifyScrolling, verifyStack } from "../stack.test-flow";

test("Rust Stack relayouts the same accessible buttons without moving focus", async () => {
  await verifyStack(await openExample({ platform: "macos" }));
});

test("Stack viewports restore named overflow when toggled with the keyboard", async () => {
  await verifyScrolling(await openExample({ platform: "macos" }));
});
