import { expect, test } from "vitest";
import { openSite } from "./browser.js";

test("Check promise-backed Button actions, repeat suppression and error recovery", async () => {
  const { site } = await openSite("en/", { width: 1280, height: 720 });
  const source = site.locator("#source");
  await expect.element(source, { timeout: 30000 }).toBeVisible();
  await source.fill(`import { mount, signal, Text, View } from "nsh";
import { Button } from "astryx-nsh";
function App() {
  const calls = signal(0), errors = signal(0);
  let finish: (() => void) | undefined;
  let reject: ((reason: Error) => void) | undefined;
  return <View>
    <Button label="Async save" onClick={() => calls.update(n => n + 1)}
      clickAction={() => new Promise<void>((resolve, fail) => { finish = resolve; reject = fail; })}
      onActionError={() => errors.update(n => n + 1)} />
    <Button label="Complete" onClick={() => finish?.()} />
    <Button label="Reject" onClick={() => reject?.(new Error("expected failure"))} />
    <Text>{\`Calls: \${calls()} Errors: \${errors()}\`}</Text>
  </View>;
}
mount(App);`);
  await site.locator("#run").click();
  const stage = site.locator("#stage");
  const save = stage.getByRole("button", { name: "Async save", exact: true });
  await expect.element(save).toBeVisible();
  await save.dblClick();
  await expect.element(stage).toMatchTextContent("Calls: 1 Errors: 0");
  await expect.element(save).toHaveAttribute("aria-busy", "true");
  await save.click();
  await expect.element(stage).toMatchTextContent("Calls: 1 Errors: 0");
  await stage.getByRole("button", { name: "Complete", exact: true }).click();
  await expect.element(save).not.toHaveAttribute("aria-busy", "true");
  await save.click();
  await expect.element(stage).toMatchTextContent("Calls: 2 Errors: 0");
  await stage.getByRole("button", { name: "Reject", exact: true }).click();
  await expect.element(stage).toMatchTextContent("Calls: 2 Errors: 1");
  await expect.element(save).not.toHaveAttribute("aria-busy", "true");
  await save.click();
  await expect.element(stage).toMatchTextContent("Calls: 3 Errors: 1");
  await expect.element(save).toHaveAttribute("aria-busy", "true");
  await expect.element(site.locator("#error")).not.toBeVisible();
});
