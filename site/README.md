# Official website

The site at <https://brylie.github.io/LoomDSP/> is built with [Astro](https://astro.build) (MIT). It has the front page and the [patch library](../docs/design/patch-library.md): a page listing every patch, and a page for each one.

- `src/pages/index.astro` is the front page, and `public/style.css` is the style of every page. `src/layouts/Base.astro` holds the head, header, and footer.
- `src/lib/featured.json` lists the patches the front page shows and plays. Their names and descriptions come from the library's data.
- `src/components/Clip.astro` is the button that plays a sound clip.
- `src/pages/library/` holds the library's list page and patch page. They read the files `loom library build` writes into `public/library/` (`src/lib/library.js`), and add no words about a patch of their own: a credit's sentence, the licence's summary, and the module names all come from the data or the help pages.
- Screenshots live in `docs/images/`. The build copies them into `public/images/`, so the repository keeps one copy.
- GitHub Pages serves the site under `/LoomDSP/`, so links go through `import.meta.env.BASE_URL` (`astro.config.mjs`).
- Keep the writing style of the rest of the project: short, plain sentences, no em dashes. Write for musicians and sound designers, not developers. Do not name other products' modules.

## Preview locally

You need Node.js 22.23.4 or newer. From the repository's root:

```sh
cargo run --release -p loom-cli -- library build patch-library/patches -o site/public/library
mkdir -p site/public/images && cp docs/images/*.png site/public/images/   # git ignores these folders
node site/scripts/clips.mjs target/release/loom   # needs the flac command; git ignores the clips
cd site
npm ci
npm run dev
```

Then open <http://localhost:4321/LoomDSP/>. `npm run build` writes the site to `site/dist/`, and `npm run preview` serves that.

## The live player

`src/components/Player.astro` plays one patch with the real engine ([web player](../docs/design/web-player.md)). `featured.json` names the patch and the parameters its sliders turn. The worklet is `public/player/worklet.js`. Build the engine's file before a preview:

```sh
cargo build --profile web --target wasm32-unknown-unknown -p loom-web
cp target/wasm32-unknown-unknown/web/loom_web.wasm site/public/player/   # git ignores it
```

A library patch with `self_playing` and `featured` in its metadata gets a Play button in the library ([the play flags](../docs/design/patch-library.md#the-play-flags)). Listen to it there, on a phone too, before you feature it.

## Sound clips

`scripts/clips.mjs` renders a clip of each patch in `featured.json` with `loom render`, brings the clips to one loudness, fades the end out, and packs them as FLAC ([ADR-0026](../docs/adr/0026-browser-demo-feasibility.md)). Every build renders them again, so a clip is never older than its patch. A patch that needs a player makes no sound here, and the script stops and says so.

With a worktree's own target folder, give the script the path of the `loom` command there.

## Screenshots of patches

Each patch in `featured.json` needs `docs/images/patch-<stem>.png`: real pixels of the app's canvas while the patch plays, with nothing redrawn. A build machine has no GPU, so these are made by hand, with the commands below and a crop. Make them again when the look of modules changes.

```sh
loom-app patch-library/patches/<stem>.ron --screenshot-window window.png --size 2000x1240 --scale 2 --frames 200000
```

The first patch, at the top of the page, is 2880 by 1300 pixels, cut from the canvas's top-left corner just under the toolbar (from x 16, y 96 in the 4000 by 2480 render). The others are 1200 by 750: cut 1800 by 1125 from the same corner and scale it to two thirds, so the text stays readable.

The README pictures and the social preview are made the same way:

- `docs/images/readme-subtractive.png` (2720 by 1320) is the whole window, with the inspector showing the filter:
  `loom-app patch-library/patches/subtractive.ron --screenshot-window readme-subtractive.png --size 1700x825 --scale 1.6 --frames 200000 --sidebar --select 4`
- `docs/images/readme-fm-feedback.png` (2400 by 840) is the canvas of `fm-feedback.ron`, from the command above, cut around its tiles with a small margin at the picture's aspect, and scaled to size.
- `docs/images/social-preview.png` (1280 by 640) is `docs/images/social-preview.html` drawn at 1280 by 640 in any browser. It embeds `readme-subtractive.png`, so make it again after that one.

## Deploy

`.github/workflows/pages.yml` builds the site on every push to `main` that changes the site, the screenshots, the module help pages, or the patch library, and deploys it. A pull request that changes the site or the library builds it without deploying. One-time setup: in the GitHub repository, open Settings, Pages, and set Source to GitHub Actions.

## Desktop downloads

Pages reads [GitHub Releases](https://github.com/brylie/LoomDSP/releases) after the release workflow finishes uploading files. Astro builds the [download section](../docs/design/releases.md#downloads-on-the-website) from that snapshot. There is no request from a visitor's browser. The build works offline without a snapshot and links to the releases page.

To preview the download buttons from `site/` after preparing the library and images, run:

```sh
export LOOM_RELEASES_FILE="$(mktemp)"
gh api --paginate --slurp 'repos/brylie/LoomDSP/releases?per_page=100' | jq 'add | map(select(.draft == false))' > "$LOOM_RELEASES_FILE"
npm run build
node --test scripts/releases.test.mjs
npm run preview
```

Keep the snapshot outside the site. Unset `LOOM_RELEASES_FILE` and rebuild to check the fallback.
