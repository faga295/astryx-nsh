import { test } from "nsh/test";
import { openExample } from "../../open-example";
import { verifyChatToolCalls } from "../chat-tool-calls-flow";

test("Rust sends a chat message and discloses the assistant's tools", async () => {
  await verifyChatToolCalls(await openExample());
});
