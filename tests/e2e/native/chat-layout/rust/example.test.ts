import { test } from "nsh/test";
import { openExample } from "../../open-example";
import { verifyChatLayout } from "../chat-flow";

test("rust sends a message and opens the assistant's tool result", async () => {
  await verifyChatLayout(await openExample({ locale: "en-US", localeSettings: { languages: ["en-US"] } }));
});
