import { readFileSync } from "node:fs";
import { publicDir } from "astro:config/server";

const relatedProps = new Map([
  ["DropdownMenu", ["DropdownMenuItem", "DropdownMenuSubMenu"]],
  ["Field", ["FieldLabel"]],
  ["Selector", ["SelectorOption"]],
  ["List", ["ListItem"]],
  ["Stack", ["HStack", "VStack", "StackItem"]],
]);

export function readSample(name: string) {
  return readFileSync(new URL(`samples/${name}`, publicDir), "utf8");
}

export function readComponentApi(component: string) {
  const api = readSample("api.d.ts");
  const names = [component, ...(relatedProps.get(component) ?? [])];
  const props = names.flatMap((name) => {
    const declaration = api.match(
      new RegExp("export interface " + name + "Props[^{}]*\\{[\\s\\S]*?\\n\\}"),
    );
    return declaration ? [declaration[0]] : [];
  });
  return (props.length ? props.join("\n\n") : api).trim();
}
