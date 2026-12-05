import { test } from "nsh/test";
import { chooseLastAction } from "./menu-flow";

test("the TSX overflow menu selects an action and restores focus", chooseLastAction);
