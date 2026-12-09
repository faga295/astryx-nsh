import { expect, open, test } from "nsh/test";

const openParity = () =>
  open("./fixtures/ToastViewportParity.tsx", {
    platform: "macos",
    width: 900,
    height: 700,
  });

test("TSX ToastViewport bottomEnd aligns trailing edges (Short then Wide)", async () => {
  const app = await openParity();
  await app.press("role:button[Show Short]");
  await app.waitFor("END_SHORT");
  await app.press("role:button[Show Wide]");
  await app.waitFor("END_WIDE");

  const shortBox = app.layout("END_SHORT")!;
  const wideBox = app.layout("END_WIDE")!;
  const shortRight = shortBox.x + shortBox.width;
  const wideRight = wideBox.x + wideBox.width;
  expect(Math.abs(shortRight - wideRight)).toBeLessThanOrEqual(2);
});

test("TSX ToastViewport bottomEnd aligns trailing edges (Wide then Short)", async () => {
  const app = await openParity();
  await app.press("role:button[Show Wide]");
  await app.waitFor("END_WIDE");
  await app.press("role:button[Show Short]");
  await app.waitFor("END_SHORT");

  const shortBox = app.layout("END_SHORT")!;
  const wideBox = app.layout("END_WIDE")!;
  const shortRight = shortBox.x + shortBox.width;
  const wideRight = wideBox.x + wideBox.width;
  expect(Math.abs(shortRight - wideRight)).toBeLessThanOrEqual(2);
});

test("TSX ToastViewport bottomEnd follows InternationalizationProvider RTL and live locale toggle", async () => {
  const app = await openParity();
  await app.press("role:button[Go RTL]");
  await app.waitFor("role:button[Show Short]");
  await app.press("role:button[Show Short]");
  await app.waitFor("END_SHORT");
  await app.press("role:button[Show Wide]");
  await app.waitFor("END_WIDE");

  const shortText = app.layout("Short")!;
  const wideText = app.layout(
    "A much longer toast notification message for trailing edge",
  )!;
  expect(shortText.x).toBeLessThan(200);
  expect(Math.abs(shortText.x - wideText.x)).toBeLessThanOrEqual(2);

  await app.press("role:button[Toggle Locale]");
  await app.wait(60);
  const ltrShort = app.layout("END_SHORT")!;
  const ltrWide = app.layout("END_WIDE")!;
  expect(ltrShort.x).toBeGreaterThan(500);
  expect(
    Math.abs(ltrShort.x + ltrShort.width - (ltrWide.x + ltrWide.width)),
  ).toBeLessThanOrEqual(2);
});

test("Sibling ToastViewport consumes 0 gap with omitted, undefined, or null children", async () => {
  const app1 = await openParity();
  await app1.press("role:button[Go Sibling Omitted]");
  await app1.waitFor("Main Omitted");
  expect(app1.layout("id:main-omitted")!.height).toBe(700);
  await app1.press("role:button[Trigger Sibling Toast]");
  await app1.waitFor("Sibling Toast Body");
  expect(app1.layout("id:main-omitted")!.height).toBe(700);
  expect(app1.layout("SIBLING_END")!.x).toBeGreaterThan(500);

  const app2 = await openParity();
  await app2.press("role:button[Go Sibling Undef]");
  await app2.waitFor("Main Undef");
  expect(app2.layout("id:main-undef")!.height).toBe(700);

  const app3 = await openParity();
  await app3.press("role:button[Go Sibling Null]");
  await app3.waitFor("Main Null");
  expect(app3.layout("id:main-null")!.height).toBe(700);
});

test("Dynamic children inside ToastViewport start with 0 gap and mount when becoming truthy", async () => {
  const app = await openParity();
  await app.press("role:button[Go Dynamic Child]");
  await app.waitFor("role:button[Make Ready]");
  expect(app.layout("id:dynamic-main")!.height).toBe(700);

  await app.press("role:button[Make Ready]");
  await app.waitFor("Dynamic Child Loaded", { timeout: 1000 });
  expect(app.shows("Dynamic Child Loaded")).toBe(true);
});

test("TSX Toast forwards ComponentHostProps reactively without eager getter reads", async () => {
  const app = await openParity();
  await app.press("role:button[Go Host Props]");
  await app.waitFor("Standalone Host Toast");
  await app.waitFor("ref=yes reads=1");

  expect(app.layout("id:toast-host-1")).not.toBeNull();
  expect(app.accessibility("id:toast-host-1")?.label).toBe("Toast region 1");
  expect(app.accessibility("id:toast-host-1")?.description).toBe(
    "desc-toast-host-1",
  );

  await app.press("role:button[Update Host Props]");
  await app.waitFor("label:Toast region 2");
  expect(app.layout("id:toast-host-2")).not.toBeNull();
  expect(app.accessibility("id:toast-host-2")?.description).toBe(
    "desc-toast-host-2",
  );
});

test("TSX ToastViewport preserves surviving toast state and timers across add, ignore, and overwrite", async () => {
  const app = await openParity();
  await app.press("role:button[Go Stability]");
  await app.waitFor("role:button[Show Stateful A]");

  await app.press("role:button[Show Stateful A]");
  await app.waitFor("clicks=0 m=1");
  await app.press("role:button[Inc A]");
  await app.waitFor("clicks=1 m=1");

  await app.wait(120);
  await app.press("role:button[Ignore A]");
  expect(app.shows("Ignored A")).toBe(false);
  expect(app.shows("clicks=1 m=1")).toBe(true);

  await app.wait(120);
  await app.press("role:button[Show B]");
  await app.waitFor("Toast B");
  expect(app.shows("clicks=1 m=1")).toBe(true);

  await app.press("role:button[Overwrite B]");
  await app.waitFor("Toast B2");
  expect(app.shows("clicks=1 m=1")).toBe(true);

  await app.wait(300);
  expect(app.shows("Body A1")).toBe(false);
  expect(app.shows("Toast B2")).toBe(true);
  expect(app.shows("hides=A1:auto;")).toBe(true);

  await app.press("role:button[Show Rich JSX]");
  await app.waitFor("Rich JSX Body");
  await app.press("role:button[Undo Action]");
  await app.waitFor("hides=A1:auto;undo;");
});

test("TSX ToastViewport hides all toasts for maxVisible <= 0", async () => {
  const app = await openParity();
  await app.press("role:button[Go MaxZero]");
  await app.waitFor("role:button[Show Short]");
  await app.press("role:button[Show Short]");
  await app.wait(80);
  expect(app.shows("END_SHORT")).toBe(false);

  await app.press("role:button[Set Negative]");
  await app.press("role:button[Show Wide]");
  await app.wait(80);
  expect(app.shows("END_WIDE")).toBe(false);
});
