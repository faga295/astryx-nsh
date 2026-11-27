import { readFileSync, readdirSync, statSync } from "node:fs";
import { z } from "astro/zod";

export const guides = {
  home: { kind: "guide", id: "home", slug: "installation/" },
  theme: { kind: "guide", id: "theme", slug: "theme/" },
  playground: { kind: "guide", id: "playground", slug: "playground/" },
} as const;

export const supportSamples = {
  Blank: "examples/blank/App.tsx",
  Theme: "examples/theme/App.tsx",
};

const examplePath = z.string().regex(/^(?:[\w-][\w.-]*\/)*[\w-][\w.-]*$/);
const text = z.string().trim().min(1);
const localizedCopy = z.strictObject({
  description: text,
  keyboard: z.union([text, z.array(text).min(1)]).transform((paragraphs) =>
    typeof paragraphs === "string" ? [paragraphs] : paragraphs),
  notes: z.array(text).optional(),
});
const docEntry = z.strictObject({
  id: z.string().regex(/^[A-Z][A-Za-z0-9]*$/),
  slug: z.string().regex(/^(?:[a-z0-9]+(?:-[a-z0-9]+)*\/)?$/),
  rustExample: examplePath.endsWith(".rs"),
  rustSample: z.string().regex(/^[\w-][\w.-]*\.rs$/).optional(),
  tsxExample: examplePath.endsWith(".tsx"),
  copy: z.strictObject({ en: localizedCopy, zh: localizedCopy }),
});

export type ComponentDoc = z.infer<typeof docEntry> & {
  kind: "component";
  rustSample: string;
};

function reserve(owners: Map<string, string>, value: string, field: string, file: string) {
  const key = value.toLowerCase();
  const previous = owners.get(key);
  if (previous !== undefined) {
    throw new Error(`${file}: duplicate ${field} ${JSON.stringify(value)} (also used by ${previous})`);
  }
  owners.set(key, file);
}

export function loadCatalog(siteRoot: URL): ComponentDoc[] {
  const directory = new URL("src/catalog/", siteRoot);
  const repoRoot = new URL("../../", siteRoot);
  const ids = new Map(Object.keys(supportSamples).map((id) => [id.toLowerCase(), "the " + id + " support sample"]));
  const routes = new Map<string, string>(Object.values(guides).map(({ id, slug }) => [slug, "the " + id + " guide"]));
  routes.set("en/", "the English locale");
  const rustSamples = new Map<string, string>();

  const files = readdirSync(directory).filter((file) => file.endsWith(".json")).sort();
  const components = files.map((file): ComponentDoc => {
    const label = "catalog/" + file;
    const input = readFileSync(new URL(file, directory), "utf8");
    let entry: z.infer<typeof docEntry>;
    try {
      entry = docEntry.parse(JSON.parse(input));
    } catch (error) {
      throw new Error(label + ": " + (error instanceof Error ? error.message : String(error)));
    }

    const rustSample = entry.rustSample ?? entry.id + ".rs";
    reserve(ids, entry.id, "component id", label);
    reserve(routes, entry.slug, "route", label);
    reserve(rustSamples, rustSample, "published Rust example filename", label);

    for (const path of [entry.rustExample, entry.tsxExample]) {
      if (!statSync(new URL(path, repoRoot), { throwIfNoEntry: false })?.isFile()) {
        throw new Error(label + ": example does not exist: " + path);
      }
    }
    return { kind: "component", ...entry, rustSample };
  });

  if (!routes.has("")) throw new Error("catalog: one component must use the root route (an empty slug)");
  return components;
}
