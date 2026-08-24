// bundle-components.mjs
// Bundles every component in ../components/*.tsx into ONE self-contained
// web-component bundle at ../public/wc/all.js, so the Leptos frontends load
// a single file to get all React widgets:
//
//   <script src="/wc/all.js"></script>
//   <rx-button label="..."></rx-button>
//
// React is bundled in once and shared by every component (one 60KB tax,
// not 60KB per component). Run via: node scripts/bundle-components.mjs
// (or scripts/build-nexcom.sh).

import { build } from "esbuild";
import { readdirSync } from "node:fs";
import { join, basename, extname } from "node:path";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("..", import.meta.url));
const componentsDir = join(root, "components");
const outDir = join(root, "public", "wc");

const files = readdirSync(componentsDir).filter((f) => f.endsWith(".tsx"));

if (files.length === 0) {
  console.log("No components in components/ — nothing to bundle.");
  process.exit(0);
}

// Convention: components/<tag-name>.tsx exports register<TagName>() where
// TagName is the camelCased tag (rx-button -> RxButton -> registerRxButton).
const imports = files.map((f) => {
  const name = basename(f, extname(f));
  const camelName = name
    .split("-")
    .map((p) => p[0].toUpperCase() + p.slice(1))
    .join("");
  return `import { register${camelName} } from ${JSON.stringify(join(componentsDir, f))};`;
});

const entryCode = `
  ${imports.join("\n")}
  const registers = [${files
    .map((f) => {
      const name = basename(f, extname(f));
      const camelName = name
        .split("-")
        .map((p) => p[0].toUpperCase() + p.slice(1))
        .join("");
      return `register${camelName}`;
    })
    .join(", ")}];
  for (const register of registers) register();
`;

await build({
  stdin: {
    contents: entryCode,
    resolveDir: componentsDir,
    sourcefile: "all.entry.tsx",
    loader: "tsx",
  },
  bundle: true,
  format: "esm",
  minify: true,
  platform: "browser",
  outfile: join(outDir, "all.js"),
});

console.log(`  bundled ${files.length} component(s) -> public/wc/all.js`);
console.log("Load it from the Leptos pages via <script src=\"/wc/all.js\"></script>");