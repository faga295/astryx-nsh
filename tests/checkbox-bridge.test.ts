import { expect, open, test } from "nsh/test";

const fixture = "./fixtures/CheckboxBridge.tsx";
// NSH's default headless platform is iOS, where Tab does not traverse views.
const openFixture = () => open(fixture, { platform: "macos", width: 560, height: 960 });
const openLifecycleFixture = () => open("./fixtures/CheckboxLifecycleBridge.tsx", { platform: "macos", width: 560, height: 960 });

test("CheckboxInput sends positional arguments and one cancellable event to both callbacks", async () => {
  const app = await openFixture();
  await app.press("role:checkbox[Protocol]");
  await app.waitFor("Change true/true/false/choice/on/true; Action true/true/false");
  // Neither handler adopted the value: even a successful action restores it.
  expect(app.accessibility("role:checkbox[Protocol]")?.checked).toBe("mixed");
  expect(app.accessibility("role:checkbox[Protocol]")?.busy).toBe(false);
  await app.press("role:checkbox[Cancel action]");
  await app.waitFor("Cancelled true; actions 0");
  expect(app.accessibility("role:checkbox[Cancel action]")?.checked).toBe("false");
  expect(app.shows("Unexpected cancelled action")).toBe(false);
});

test("CheckboxInput ignores a Promise returned by void onChange", async () => {
  const app = await openFixture();
  await app.press("role:checkbox[Void callback]");
  await app.waitFor("Action before onChange promise settles");
  expect(app.accessibility("role:checkbox[Void callback]")?.busy).toBe(false);
  await app.press("role:button[Finish void callback]");
  await app.waitFor("Void onChange promise settled");
});

test("CheckboxInput waits for changeAction, blocks duplicates, and recovers after rejection and throw", async () => {
  const app = await openFixture();
  const checkbox = "role:checkbox[Deferred action]";
  await app.press(checkbox);
  await app.waitFor("Deferred started 1");
  expect(app.accessibility(checkbox)?.checked).toBe("true");
  expect(app.accessibility(checkbox)?.busy).toBe(true);
  await app.press(checkbox);
  expect(app.shows("Deferred started 1")).toBe(true);
  await app.press("role:button[Reject deferred]");
  await app.waitFor("Deferred rejected 1");
  expect(app.accessibility(checkbox)?.busy).toBe(false);
  expect(app.accessibility(checkbox)?.checked).toBe("false");
  await app.press(checkbox);
  await app.waitFor("Deferred started 2");
  await app.press("role:button[Resolve deferred]");
  await app.waitFor("Deferred resolved 2");
  expect(app.accessibility(checkbox)?.busy).toBe(false);
  expect(app.accessibility(checkbox)?.checked).toBe("false");
  await app.press("role:checkbox[Throwing action]");
  await app.waitFor("Thrown attempts 1");
  expect(app.accessibility("role:checkbox[Throwing action]")?.busy).toBe(false);
  await app.press("role:checkbox[Throwing action]");
  await app.waitFor("Thrown attempts 2");
});

test("CheckboxInput allows concurrent actions once the owner adopts the optimistic value", async () => {
  const app = await openFixture();
  const checkbox = "role:checkbox[Adopted value]";
  await app.press(checkbox);
  await app.waitFor("Concurrent started 1; requested true; finished 0");
  expect(app.accessibility(checkbox)?.busy).toBe(false);
  expect(app.accessibility(checkbox)?.checked).toBe("true");
  await app.press(checkbox);
  await app.waitFor("Concurrent started 2; requested false; finished 0");
  expect(app.accessibility(checkbox)?.busy).toBe(false);
  expect(app.accessibility(checkbox)?.checked).toBe("false");
  // Settle the second action first. Its completion cannot discard the
  // transition group while the first action is pending.
  await app.press("role:button[Finish newest action]");
  await app.waitFor("Concurrent started 2; finished 1");
  expect(app.accessibility(checkbox)?.checked).toBe("false");
  await app.press("role:button[Finish newest action]");
  await app.waitFor("Concurrent started 2; finished 2");
  expect(app.accessibility(checkbox)?.checked).toBe("false");
  expect(app.accessibility(checkbox)?.busy).toBe(false);
});

test("CheckboxInput focus callbacks carry the input snapshot", async () => {
  const app = await openFixture();
  // Reaching a control by Tab leaves its controlled mixed value unchanged.
  for (let index = 0; index < 11; index++) await app.keyboard.press("tab");
  await app.waitFor("Focused focus-field/true/true");
  await app.keyboard.press("tab");
  await app.waitFor("Blurred focus-field/true/true");
});


test("CheckboxInput decides cancellation before onChange Promise microtasks", async () => {
  const app = await openFixture();
  await app.press("role:checkbox[Late cancellation]");
  await app.waitFor("Late defaultPrevented true");
  await app.waitFor("Late cancellation action ran");
  expect(app.accessibility("role:checkbox[Late cancellation]")?.busy).toBe(false);
  expect(app.accessibility("role:checkbox[Late cancellation]")?.checked).toBe("false");
});

test("CheckboxInput skips changeAction after onChange throws and allows a successful retry", async () => {
  const app = await openLifecycleFixture();
  const checkbox = "role:checkbox[Throwing change]";
  await app.press(checkbox);
  await app.waitFor("Change attempts 1; actions 0");
  expect(app.accessibility(checkbox)?.checked).toBe("false");
  expect(app.accessibility(checkbox)?.busy).toBe(false);
  await app.press(checkbox);
  await app.waitFor("Change attempts 2; actions 1");
  expect(app.accessibility(checkbox)?.checked).toBe("true");
  expect(app.accessibility(checkbox)?.busy).toBe(false);
});

test("CheckboxInput restores the latest controlled value after a pending action", async () => {
  const app = await openLifecycleFixture();
  const checkbox = "role:checkbox[Changing owner]";
  await app.press(checkbox);
  await app.waitFor("Group started 1; requested true; finished 0");
  expect(app.accessibility(checkbox)?.checked).toBe("true");
  expect(app.accessibility(checkbox)?.busy).toBe(false);
  await app.press("role:button[Set owner indeterminate]");
  await app.waitFor("Owner value indeterminate");
  expect(app.accessibility(checkbox)?.checked).toBe("true");
  expect(app.accessibility(checkbox)?.busy).toBe(true);
  await app.press("role:button[Finish newest group action]");
  await app.waitFor("Group started 1; finished 1; last 1");
  expect(app.accessibility(checkbox)?.checked).toBe("mixed");
  expect(app.accessibility(checkbox)?.busy).toBe(false);
});

test("CheckboxInput keeps the latest optimism until concurrent actions settle against the latest owner value", async () => {
  const app = await openLifecycleFixture();
  const checkbox = "role:checkbox[Changing owner]";
  await app.press(checkbox);
  await app.waitFor("Group started 1; requested true; finished 0");
  expect(app.accessibility(checkbox)?.busy).toBe(false);
  await app.press(checkbox);
  await app.waitFor("Group started 2; requested false; finished 0");
  expect(app.accessibility(checkbox)?.checked).toBe("false");
  expect(app.accessibility(checkbox)?.busy).toBe(false);
  await app.press("role:button[Set owner indeterminate]");
  await app.waitFor("Owner value indeterminate");
  expect(app.accessibility(checkbox)?.checked).toBe("false");
  expect(app.accessibility(checkbox)?.busy).toBe(true);
  // The newest action settles first, while the older action keeps the group alive.
  await app.press("role:button[Finish newest group action]");
  await app.waitFor("Group started 2; finished 1; last 2");
  expect(app.accessibility(checkbox)?.checked).toBe("false");
  expect(app.accessibility(checkbox)?.busy).toBe(true);
  await app.press("role:button[Finish newest group action]");
  await app.waitFor("Group started 2; finished 2; last 1");
  expect(app.accessibility(checkbox)?.checked).toBe("mixed");
  expect(app.accessibility(checkbox)?.busy).toBe(false);
});
