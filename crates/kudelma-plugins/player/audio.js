/* Audio engine for the portable Kudelma player. Note timing and the
   continuous pedal are resolved in audio frames, also for the studies. */
class Concert {
  constructor(module, rate, notify) {
    this.e = new WebAssembly.Instance(module).exports;
    this.e.init(rate);
    this.rate = rate;
    this.notify = notify;
    this.frame = this.deadline = 0;
    this.list = null;
    this.damper = this.automated = 0;
    this.live = new Uint8Array(128);
    this.track = new Uint8Array(128);
    const pos = this.e.render(0);
    this.left = new Float32Array(this.e.memory.buffer, pos, 1024);
    this.right = new Float32Array(this.e.memory.buffer, pos + 4096, 1024);
    this.lastL = this.lastR = this.cutL = this.cutR = this.cut = 0;
    this.fade = Math.max(16, Math.round(0.004 * rate));
  }
  cc(index, value) {
    if (index === 1) {
      this.damper = value;
      this.pedal();
    } else this.e.control(index, value);
  }
  pedal() {
    this.e.control(1, Math.max(this.damper, this.automated));
  }
  key(source, key, v) {
    if (key < 21 || key > 108) return;
    source[key] = v > 0;
    if (v > 0 || (!this.live[key] && !this.track[key])) this.e.note(key, v);
    if (v > 0) this.deadline = this.frame + 41 * this.rate;
  }
  end() {
    this.list = null;
    this.automated = 0;
    this.pedal();
    for (let k = 21; k <= 108; k++) if (this.track[k]) this.key(this.track, k, 0);
    this.notify(-1);
  }
  silence() {
    this.cutL = this.lastL;
    this.cutR = this.lastR;
    this.cut = this.fade;
    this.damper = this.automated = 0;
    this.list = null;
    this.live.fill(0);
    this.track.fill(0);
    this.e.clear();
    this.deadline = this.frame;
    this.notify(-1);
  }
  command(args) {
    const [type, a, b] = args;
    switch (type) {
      case 'note':
        this.key(this.live, a, b);
        break;
      case 'control':
        this.cc(a, b);
        break;
      case 'stop':
        this.end();
        break;
      case 'panic':
        this.silence();
        break;
      case 'start':
        if (this.list) this.end();
        this.list = a;
        this.origin = this.frame;
        this.next = 0;
        this.report = this.frame;
        break;
    }
  }
  audio(left, right) {
    let i = 0;
    while (i < left.length) {
      let count = Math.min(1024, left.length - i);
      if (this.list) {
        while (this.next < this.list.length) {
          const item = this.list[this.next];
          const between = Math.round(item[0] * this.rate) + this.origin - this.frame;
          if (between > 0) {
            count = Math.min(count, between);
            break;
          }
          if (item[1] === 0) this.key(this.track, item[2], item[3]);
          else if (item[2] === 1) {
            this.automated = item[3];
            this.pedal();
          }
          this.next++;
        }
        if (this.next === this.list.length) this.end();
        else if (this.frame >= this.report) {
          this.notify((this.frame - this.origin) / this.rate);
          this.report = this.frame + this.rate / 40;
        }
      }
      const playing = this.frame < this.deadline;
      if (playing) this.e.render(count);
      const stop = i + count;
      for (let j = 0; i < stop; i++, j++) {
        let a = playing ? this.left[j] : 0,
          b = playing ? this.right[j] : 0;
        if (this.cut > 0) {
          const r = this.cut-- / this.fade;
          a += r * (this.cutL - a);
          b += r * (this.cutR - b);
        }
        left[i] = a;
        right[i] = b;
        this.lastL = a;
        this.lastR = b;
      }
      this.frame += count;
    }
  }
}
