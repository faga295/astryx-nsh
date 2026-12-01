import { test } from "nsh/test";
import { openExample } from "../../open-example";
import { exercise } from "../field-flow";

test("field example interaction", async () => {
  await exercise(
    await openExample({
      locale: "en-US",
      localeSettings: { languages: ["en-US"] },
    }),
  );
});
