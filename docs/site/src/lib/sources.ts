import { readFileSync } from "node:fs";
import { publicDir } from "astro:config/server";

export function readSample(name: string) {
  return readFileSync(new URL(`samples/${name}`, publicDir), "utf8");
}
