# Official website

The site at <https://brylie.github.io/LoomDSP/> is built with [Astro](https://astro.build) (MIT). It has the front page and the [patch library](../docs/design/patch-library.md): a page listing every patch, and a page for each one.

- `src/pages/index.astro` is the front page, and `public/style.css` is the style of every page. `src/layouts/Base.astro` holds the head, header, and footer.
- `src/pages/library/` holds the library's list page and patch page. They read the files `loom library build` writes into `public/library/` (`src/lib/library.js`), and add no words about a patch of their own: a credit's sentence, the licence's summary, and the module names all come from the data or the help pages.
- Screenshots live in `docs/images/`. The build copies them into `public/images/`, so the repository keeps one copy.
- GitHub Pages serves the site under `/LoomDSP/`, so links go through `import.meta.env.BASE_URL` (`astro.config.mjs`).
- Keep the writing style of the rest of the project: short, plain sentences, no em dashes. Write for musicians and sound designers, not developers. Do not name other products' modules.

## Preview locally

You need Node.js 22.23.4 or newer. From the repository's root:

```sh
cargo run --release -p loom-cli -- library build patch-library/patches -o site/public/library
mkdir -p site/public/images && cp docs/images/*.png site/public/images/   # git ignores both folders
cd site
npm ci
npm run dev
```

Then open <http://localhost:4321/LoomDSP/>. `npm run build` writes the site to `site/dist/`, and `npm run preview` serves that.

## Deploy

`.github/workflows/pages.yml` builds the site on every push to `main` that changes the site, the screenshots, the module help pages, or the patch library, and deploys it. A pull request that changes the site or the library builds it without deploying. One-time setup: in the GitHub repository, open Settings, Pages, and set Source to GitHub Actions.
