"""Build the offline piano player. No package manager, server or network needed."""

import base64
import html
import json
import re
import shutil

from artifact import BUILD, DIST, HOME, ROOT, instrument
import plate


source = HOME / "player"
DIST.mkdir(parents=True, exist_ok=True)
wasm = BUILD / "kudelma_plugins.wasm"
shutil.copyfile(instrument(browser=True), wasm)
studies = ["dawn2", "damper", "mid", "registers"]
music = [json.loads((source / (name + ".json")).read_text()) for name in studies]


def icon(match):
    """Expand a local SVG icon reference without external resources."""
    name = match[1]
    width = 28 if name == "pedal" else 24
    return f'<svg aria-hidden="true" viewBox="0 0 {width} 24"><use href="#{name}"></use></svg>'


page = re.sub(r"@@([a-z]+)@@", icon, (source / "template.html").read_text())
for key, value in {
    "PLATE": plate.pair(),
    "STYLE": (source / "design.css").read_text(),
    "WASM": base64.b64encode(wasm.read_bytes()).decode(),
    "MUSIC": json.dumps(music, separators=(",", ":")),
    "ENGINE": (source / "audio.js").read_text(),
    "PLAYER": (source / "player.js").read_text(),
    "LICENSE": html.escape((ROOT / "LICENSE").read_text()),
}.items():
    slot = "@@" + key + "@@"
    if slot not in page:
        raise SystemExit("Missing template field " + key)
    page = page.replace(slot, value)
if "@@" in page:
    raise SystemExit("Unfilled template field")
(DIST / "Pianos.html").write_text(page)
print("Built", DIST / "Pianos.html")
