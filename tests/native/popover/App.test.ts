import { test } from "nsh/test";
import { openExample } from "../open-example";
import { verifyEdgeFlip, verifyPopover } from "./popover.test-flow";

test("TSX Popover anchors, dismisses and returns keyboard focus", async () => {
  await verifyPopover(await openExample(), 1);
});

test("TSX Popover flips above its bottom-edge trigger", async () => {
  await verifyEdgeFlip(await openExample());
});
