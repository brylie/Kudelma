// Runs a patch on the browser's audio thread (docs/design/web-player.md).
// One WebAssembly instance holds the whole engine (ADR-0003). This scope has
// no TextEncoder or TextDecoder, so text arrives and leaves as bytes.
const NONE = 0xffffffff;

class Patch extends AudioWorkletProcessor {
  constructor({ processorOptions }) {
    super();
    this.loom = null;
    this.port.onmessage = ({ data }) => this.turn(data);
    this.open(processorOptions).catch((error) => this.fail(String(error)));
  }

  async open({ engine, patch, controls, example }) {
    const { instance } = await WebAssembly.instantiate(engine);
    const loom = instance.exports;
    const open = example ? loom.web_open_example : loom.web_open;
    const refused = open(this.write(loom, patch), sampleRate);
    if (refused) {
      this.port.postMessage({ refused: this.read(loom, refused) });
      return;
    }
    this.controls = controls.map(({ module, param }) => loom.web_control(module, this.write(loom, param)) >>> 0);
    if (this.controls.includes(NONE)) throw new Error("a control is not in the patch");
    this.port.postMessage({ ready: this.controls.map((_, index) => this.state(loom, index)) });
    this.loom = loom;
  }

  write(loom, bytes) {
    const at = loom.web_text(bytes.length);
    new Uint8Array(loom.memory.buffer, at, bytes.length).set(bytes);
    return bytes.length;
  }

  read(loom, length) {
    return new Uint8Array(loom.memory.buffer, loom.web_text(0), length).slice();
  }

  state(loom, index) {
    const control = this.controls[index];
    return { index, position: loom.web_position(control), value: this.read(loom, loom.web_value(control)) };
  }

  turn({ index, position }) {
    if (!this.loom) return;
    try {
      this.loom.web_turn(this.controls[index], position);
      this.port.postMessage({ turned: this.state(this.loom, index) });
    } catch (error) {
      this.fail(String(error));
    }
  }

  fail(reason) {
    this.loom = null;
    this.port.postMessage({ failed: reason });
  }

  process(_, [output]) {
    if (!this.loom) return true;
    try {
      const at = this.loom.web_run();
      const samples = new Float32Array(this.loom.memory.buffer, at, 256);
      output[0].set(samples.subarray(0, 128));
      output[1]?.set(samples.subarray(128));
    } catch (error) {
      this.fail(String(error));
    }
    return true;
  }
}

registerProcessor("loom-patch", Patch);
