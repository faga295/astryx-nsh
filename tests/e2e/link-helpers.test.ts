import { expect, open, test } from "nsh/test";

test("router forwarding preserves IconButton actions and linkify matches", async () => {
  const app = await open("./fixtures/LinkHelpers.tsx", {platform: "macos"});
  await app.waitFor("role:link[Inbox]");
  await app.waitFor("role:link[Issue 12]");
  await app.waitFor("role:link[dev@example.org]");
  await app.waitFor("Original destinations");
  await app.waitFor("role:progressbar[Sync]");
  await app.press("role:link[Share]");
  await app.waitFor("Clicks 1 Actions 1");
  await app.press("role:link[Share]");
  await app.waitFor("Clicks 2 Actions 2");
  expect(app.shows("role:button[Share]")).toBe(false);
  await app.press("role:link[Cancel]");
  await app.waitFor("Router observed cancellation");
  expect(app.openedUrls()).toEqual([]);
  expect(app.shows("Clicks 2 Actions 2")).toBe(true);
});

test("catalog examples expose usable controls and progress indicators", async () => {
  const icons = await open("../../docs/examples/icon-button/App.tsx", {platform: "macos"});
  await icons.press("role:button[Copy]");
  await icons.waitFor("Copies: 1");
  await icons.waitFor("role:button[Unavailable]");

  const links = await open("../../docs/examples/link/App.tsx", {platform: "macos"});
  await links.press("role:link[Guide]");
  await links.waitFor("Opened guide");
  await links.press("role:button[Show details]");
  await links.waitFor("Details shown");
  await links.waitFor("role:link[Website (opens in new tab)]");

  const loading = await open("../../docs/examples/spinner/App.tsx", {platform: "android"});
  for (const label of ["Loading", "Syncing files", "Searching", "Uploading"]) {
    await loading.waitFor("role:progressbar[" + label + "]");
  }
});
