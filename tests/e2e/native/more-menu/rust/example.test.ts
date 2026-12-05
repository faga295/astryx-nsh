import { test } from "nsh/test";
import { chooseLastAction } from "../menu-flow";

test("the Rust overflow menu selects an action and restores focus", chooseLastAction);
