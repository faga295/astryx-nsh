import { test } from "nsh/test";
import { openExample } from "../../open-example";
import { verifyStack } from "../stack.test-flow";

test("Rust Stack relayouts the same accessible buttons without moving focus", async () => {
  await verifyStack(await openExample({ platform: "macos" }));
});
