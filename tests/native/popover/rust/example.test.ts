import { test } from "nsh/test";
import { openExample } from "../../open-example";
import { verifyEdgeFlip, verifyPopover } from "../popover.test-flow";

test("Rust Popover anchors, dismisses and returns keyboard focus", async () => {
  await verifyPopover(await openExample(), 1);
});

test("Rust Popover flips above its bottom-edge trigger", async () => {
  // The Rust example opens a 560 × 640 window. Give the headless desktop
  // the same viewport so the button is at its bottom edge.
  await verifyEdgeFlip(await openExample({ width: 560, height: 640 }));
});
