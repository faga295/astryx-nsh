import { copyFileSync } from "node:fs";
import { join } from "node:path";
import { loadCatalog, supportSamples } from "./lib/catalog";

const destination = process.argv[2];
if (!destination) throw new Error("Expected a samples output directory");

const siteRoot = new URL("../", import.meta.url);
const repoRoot = new URL("../../", siteRoot);
const components = loadCatalog(siteRoot);
for (const [id, source] of Object.entries(supportSamples)) {
  copyFileSync(new URL(source, repoRoot), join(destination, id + ".tsx"));
}
copyFileSync(new URL("examples/theme/theme.json", repoRoot), join(destination, "theme.json"));
for (const component of components) {
  copyFileSync(new URL(component.rustExample, repoRoot), join(destination, component.rustSample));
  copyFileSync(new URL(component.tsxExample, repoRoot), join(destination, component.id + ".tsx"));
}
