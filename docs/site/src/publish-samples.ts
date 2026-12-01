import { copyFileSync } from "node:fs";
import { join } from "node:path";
import { loadCatalog, supportSamples } from "./lib/catalog";

const destination = process.argv[2];
if (!destination) throw new Error("Expected a samples output directory");

const siteRoot = new URL("../", import.meta.url);
const docsRoot = new URL("../", siteRoot);
const components = loadCatalog(siteRoot);
for (const [id, source] of Object.entries(supportSamples)) {
  copyFileSync(new URL(source, docsRoot), join(destination, id + ".tsx"));
}
copyFileSync(new URL("examples/theme/theme.json", docsRoot), join(destination, "theme.json"));
for (const component of components) {
  copyFileSync(new URL(component.rustExample, docsRoot), join(destination, component.rustSample));
  copyFileSync(new URL(component.tsxExample, docsRoot), join(destination, component.id + ".tsx"));
}
