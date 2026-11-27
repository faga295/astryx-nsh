import { test } from "nsh/test";
import { openExample } from "../../open-example";
import { verifyDropdownMenu } from "../dropdown-menu.test-flow";

test("Rust Dropdown Menu handles keyboard actions, dismissal and focus", async () => {
  await verifyDropdownMenu(await openExample());
});
