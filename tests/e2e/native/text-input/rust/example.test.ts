import { test } from "nsh/test";
import { openExample } from "../../open-example";
import { exercise } from "../text-input-flow";

test("text-input example interaction", async () => {
  await exercise(
    await openExample({
      locale: "en-US",
      localeSettings: { languages: ["en-US"] },
    }),
  );
});
