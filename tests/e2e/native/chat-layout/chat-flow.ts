import { expect, type App } from "nsh/test";
export async function verifyChatLayout(app: App) {
  await app.waitFor("Send a message to start the conversation");
  await app.type("Message input", "  Review project  ");
  await app.submit("Message input");
  await app.waitFor("Review project");
  await app.waitFor("README reviewed.");
  await app.waitFor("Turn complete");
  expect(app.texts()).not.toContain("Send a message to start the conversation");
  await app.press("Read file · README.md · Complete");
  await app.waitFor("Found setup instructions.");
}
