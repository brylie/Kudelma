// Reads the patch library's data, which `loom library build` writes into
// public/library before Astro runs (docs/design/patch-library.md, The
// published site). The pages show what the files say and add no wording of
// their own: a credit's sentence comes from the detail file.
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";

/** The folder `loom library build -o` wrote: public/library in this project. */
const folder = join(process.cwd(), "public", "library");

/** The highest index and detail format these pages read. */
const FORMAT = 1;

/** Reads one JSON file of the library, refusing a newer format. */
function read(relative) {
  const path = join(folder, relative);
  let data;
  try {
    data = JSON.parse(readFileSync(path, "utf8"));
  } catch (error) {
    throw new Error(
      `${path}: ${error.message}. Run \`loom library build patch-library/patches -o site/public/library\` first (site/README.md).`,
    );
  }
  if (data.format > FORMAT) {
    throw new Error(`${path} has format ${data.format}; these pages read up to ${FORMAT}.`);
  }
  return data;
}

/** The index: its build time and one row per patch. */
export function index() {
  return read("index.json");
}

/** One patch's detail file. */
export function detail(stem) {
  return read(`details/${stem}.json`);
}

/**
 * A module of a patch, from its "id@version": its name and its help page in
 * the repository, both read from docs/modules, which `loom modules
 * --markdown` writes from the descriptor. A module with no page shows its
 * ID and links nowhere.
 */
export function moduleOf(kind) {
  const id = kind.split("@")[0];
  const page = `docs/modules/${id}.md`;
  const path = join(process.cwd(), "..", page);
  if (!existsSync(path)) {
    return { id, name: id, url: null };
  }
  const title = readFileSync(path, "utf8").split("\n", 1)[0].replace(/^#\s*/, "").trim();
  return { id, name: title || id, url: `https://github.com/brylie/LoomDSP/blob/main/${page}` };
}

/**
 * A credit's sentence in three parts, so the page can link the work, or the
 * name when there is no work, where it stands (patch-library.md, The credit
 * field): the words before it, the linked words, and the words after. With
 * no link, all of it is in the first part.
 */
export function creditParts(credit) {
  if (!credit.url) {
    return [credit.sentence, "", ""];
  }
  const linked = credit.work?.trim() || credit.name.trim();
  const start = credit.sentence.indexOf(`from ${linked}`) + "from ".length;
  if (start < "from ".length) {
    throw new Error(`The sentence does not name "${linked}": ${credit.sentence}`);
  }
  const end = start + linked.length;
  return [credit.sentence.slice(0, start), linked, credit.sentence.slice(end)];
}
