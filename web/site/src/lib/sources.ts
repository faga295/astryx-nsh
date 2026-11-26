import { readFileSync } from "node:fs";
import { publicDir } from "astro:config/server";

export function readSample(name: string) {
  return readFileSync(new URL(`samples/${name}`, publicDir), "utf8");
}

export function readComponentApi(component: string) {
  const api = readSample("api.d.ts");
  const props = api.match(
    new RegExp("export interface " + component + "Props[^{}]*\\{[\\s\\S]*?\\n\\}"),
  );
  return (props?.[0] ?? api).trim();
}
