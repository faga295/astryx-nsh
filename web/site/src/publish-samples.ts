import { copyFileSync } from "node:fs";
import { join } from "node:path";
import { loadCatalog, supportSamples } from "./lib/catalog";

const destination = process.argv[2];
if (!destination) throw new Error("Expected a samples output directory");

const siteRoot = new URL("../", import.meta.url);
const repoRoot = new URL("../../", siteRoot);
const components = loadCatalog(siteRoot);
for (const name of [...supportSamples.map((id) => id + ".tsx"), "theme.json"]) {
  copyFileSync(new URL("playground/" + name, repoRoot), join(destination, name));
}
for (const component of components) {
  copyFileSync(new URL(component.rustExample, repoRoot), join(destination, component.rustSample));
  copyFileSync(new URL(component.tsxExample, repoRoot), join(destination, component.id + ".tsx"));
}
