import type { openExample } from "../open-example";

export async function exercise(app: Awaited<ReturnType<typeof openExample>>) {
  await app.waitFor("Shown on your profile");
  await app.press("text:Display name · Required");
  await app.waitFor("Editing display name");
  await app.type("Your name", "Ada");
  await app.waitFor("Ready to save");
}
