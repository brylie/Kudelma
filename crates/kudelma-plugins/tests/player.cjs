// Compare the native stereo performance with the same keyboard in WebAssembly.
// Run after tools/build.py --test and tools/player.py.
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const root = path.resolve(__dirname, '..');
const build = path.resolve(process.argv[2] || path.join(root, 'target'));
const program = new WebAssembly.Module(fs.readFileSync(path.join(build, 'kudelma_plugins.wasm')));
const events = JSON.parse(fs.readFileSync(path.join(root, 'player/dawn2.json'), 'utf8'));
const rate = 48000;
const frames = Math.round(events.at(-1)[0] * rate);
for (const upright of [false, true]) {
  const name = upright ? 'U' : 'G';
  const file = fs.readFileSync(path.join(build, 'native' + name + '.f32'));
  const native = new Float32Array(file.buffer, file.byteOffset, file.byteLength / 4);
  assert.equal(native.length, frames * 2);
  const api = new WebAssembly.Instance(program).exports;
  api.init(rate);
  api.control(11, +upright);
  for (let i = 0; i < 13; ++i) api.control(i, api.factory(+upright, false, i));
  api.clear();
  const address = api.render(0);
  const samples = new Float32Array(api.memory.buffer, address, 2048);
  let frame = 0,
    error = 0,
    maximum = 0,
    sum = 0;
  for (const [seconds, control, key, value] of events) {
    const next = Math.round(seconds * rate);
    while (frame < next) {
      const n = Math.min(next - frame, 128);
      assert.equal(api.render(n), address);
      for (let i = 0; i < n; ++i, ++frame) {
        for (let channel = 0; channel < 2; ++channel) {
          const ref = native[2 * frame + channel];
          const delta = samples[1024 * channel + i] - ref;
          maximum = Math.max(maximum, Math.abs(delta));
          sum += ref * ref;
          error += delta * delta;
        }
      }
    }
    // Represent the pedal at exactly the resolution of the MIDI controller.
    if (control) api.control(key, 100 * Math.fround(Math.round(value * 1.27) / 127));
    else api.note(key, value);
  }
  assert.equal(frame, frames);
  console.log(
    name,
    'maximum absolute difference',
    maximum,
    'RMS difference / signal',
    Math.sqrt(error / sum),
  );
  assert.ok(sum > 0 && maximum < 0.00001 && error / sum < 1e-10);
}
