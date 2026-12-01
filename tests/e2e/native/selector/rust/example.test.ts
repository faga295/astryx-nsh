import { test } from "nsh/test";
import { openExample } from "../../open-example";
import { exercise } from "../selector-flow";

test("selector example interaction", async () => {
  await exercise(
    await openExample({
      locale: "en-US",
      localeSettings: { languages: ["en-US"] },
    }),
  );
});
