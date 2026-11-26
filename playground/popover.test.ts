import { open, test } from "nsh/test";
import { verifyEdgeFlip, verifyPopover } from "../tests/popover";

test("TSX Popover anchors, dismisses and returns keyboard focus", async () => {
  await verifyPopover(await open("./Popover.tsx"), 1);
});

test("TSX Popover flips above its bottom-edge trigger", async () => {
  await verifyEdgeFlip(await open("./Popover.tsx"));
});
