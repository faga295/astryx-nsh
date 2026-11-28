import { expect, type App } from "nsh/test";

export async function verifyKeyboard(app: App) {
  const notifications = "role:checkbox[Notifications]";
  const mixed = "role:checkbox[Select all files]";
  expect(app.accessibility(mixed)?.checked).toBe("mixed");
  // The fixed upstream implementation sizes the indicator, without row padding.
  expect(app.layout(mixed)?.height).toBe(20);
  expect(app.layout(notifications)?.height).toBe(24);
  await app.keyboard.press("tab");
  await app.waitFor("Notifications focused");
  await app.keyboard.press("return");
  expect(app.accessibility(notifications)?.checked).toBe("false");
  await app.keyboard.press("space");
  await app.waitFor("On");
  await app.keyboard.press("tab");
  await app.waitFor("Notifications blurred");
  await app.keyboard.press("space");
  expect(app.accessibility(mixed)?.checked).toBe("true");
  await app.press(mixed);
  expect(app.accessibility(mixed)?.checked).toBe("false");
}

export async function verifyGuardedStates(app: App) {
  const disabled = "role:checkbox[Required by your organization]";
  const readOnly = "role:checkbox[Read-only preference]";
  const loading = "role:checkbox[Loading preference]";
  await app.keyboard.press("tab");
  await app.keyboard.press("tab");
  await app.keyboard.press("tab");
  // Pinned, unmodified NSH skips the truly disabled input. The third
  // Tab reaches read-only; retain disabled accessibility and its reason.
  await app.keyboard.press("space");
  expect(app.accessibility(disabled)?.disabled).toBe(true);
  expect(app.accessibility(disabled)?.checked).toBe("true");
  expect(app.accessibility(disabled)?.description).toBe("Managed by your administrator");
  expect(app.accessibility(readOnly)?.checked).toBe("true");
  await app.keyboard.press("tab");
  await app.keyboard.press("space");
  expect(app.accessibility(loading)?.checked).toBe("false");
  expect(app.accessibility(loading)?.busy).toBe(true);
}

export async function verifyActions(app: App) {
  await app.press("role:checkbox[Cancelled update]");
  await app.waitFor("Cancelled: 1; actions: 0");
  expect(app.accessibility("role:checkbox[Cancelled update]")?.checked).toBe("false");
  const save = "role:checkbox[Save preference]";
  await app.press(save);
  await app.waitFor("Saving true; attempt 1");
  expect(app.accessibility(save)?.checked).toBe("true");
  expect(app.accessibility(save)?.busy).toBe(true);
  await app.press(save);
  await app.waitFor("Preference saved: on");
  expect(app.accessibility(save)?.busy).toBe(false);
  await app.press("role:button[Fail next save]");
  await app.press(save);
  await app.waitFor("Save failed; try again");
  expect(app.accessibility(save)?.checked).toBe("true");
  expect(app.accessibility(save)?.busy).toBe(false);
  await app.press(save);
  await app.waitFor("Preference saved: off");
  expect(app.accessibility(save)?.checked).toBe("false");
}
