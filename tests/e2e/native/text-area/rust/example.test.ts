import { test } from "nsh/test";
import { openExample } from "../../open-example";
import { exercise } from "../text-area-flow";

test("text-area example interaction", async () => {
  await exercise(
    await openExample({
      locale: "en-US",
      localeSettings: { languages: ["en-US"] },
    }),
  );
});
