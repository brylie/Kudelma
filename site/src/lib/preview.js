// Ask the same WebAssembly engine used by the worklet for the initial
// readouts at build time. Browsers only fetch the engine after Start.
import { readFileSync } from "node:fs";

/** The exact slider positions and formatted values saved in a library patch. */
export async function preview(stem, controls) {
  const wasm = readFileSync("public/player/loom_web.wasm");
  const { instance } = await WebAssembly.instantiate(wasm);
  const loom = instance.exports;
  const write = (bytes) => {
    const start = loom.web_text(bytes.length);
    new Uint8Array(loom.memory.buffer, start, bytes.length).set(bytes);
    return bytes.length;
  };
  const read = (size) => Buffer.from(loom.memory.buffer, loom.web_text(0), size).toString();
  const refused = loom.web_open(write(readFileSync(`public/library/patches/${stem}.ron`)), 48000);
  if (refused) throw new Error(read(refused));
  return controls.map(({ name, module, param }) => {
    const id = loom.web_control(module, write(Buffer.from(param)));
    if (id === -1) throw new Error(`Missing ${param} on module ${module} of ${stem}`);
    return { name, position: loom.web_position(id), value: read(loom.web_value(id)) };
  });
}
