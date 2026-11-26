import { open, test } from "nsh/test";
import { verifyChatToolCalls } from "../../playground/chat-tool-calls-flow";

test("Rust sends a chat message and discloses the assistant's tools", async () => {
  await verifyChatToolCalls(await open("."));
});
