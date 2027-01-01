const $ = (id) => document.getElementById(id);
const clamp = (v, lo = 0, hi = 1) => Math.max(lo, Math.min(hi, v));
const names = ['C', 'C♯', 'D', 'D♯', 'E', 'F', 'F♯', 'G', 'G♯', 'A', 'A♯', 'B'];
const label = (n) => names[n % 12] + (Math.floor(n / 12) - 1);
const timecode = (t) => Math.floor(t / 60) + ':' + String(Math.floor(t % 60)).padStart(2, '0');
let toast;
function say(text, duration = 4200) {
  clearTimeout(toast);
  $('status').textContent = text;
  if (duration) toast = setTimeout(() => ($('status').textContent = ''), duration);
}
const compiled = new WebAssembly.Module(Uint8Array.from(atob(embedded), (c) => c.charCodeAt(0)));
// The page reads the native voicings without starting the audio device.
// The audio worklet owns its own instance, keyboard and delay lines.
const defaults = new WebAssembly.Instance(compiled).exports;
const profiles = [0, 1].map((piano) =>
  [0, 1].map((deep) => Array.from({ length: 13 }, (_, i) => defaults.factory(piano, deep, i))),
);
let model = 0,
  settings = profiles[0][0].slice(),
  muted = false;
let ctx,
  opening,
  post,
  serial = 0,
  queue = [];
function send(...message) {
  if (post) post(message);
  else if (opening) queue.push(message);
}
function set(i, v) {
  settings[i] = v;
  send('control', i, v);
}
function transmit() {
  // Choose the physical instrument before applying the pedals.
  for (const i of [11, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10]) post(['control', i, settings[i]]);
  post(['control', 12, settings[12] || 0]);
}
async function connect() {
  ctx = new (window.AudioContext || window.webkitAudioContext)({ latencyHint: 'interactive' });
  const running = ctx.resume();
  if (ctx.sampleRate < 32000 || ctx.sampleRate > 192000)
    throw Error('Use an audio device between 32 and 192 kHz.');
  const volume = ctx.createGain();
  volume.gain.value = 1;
  volume.connect(ctx.destination);
  if (ctx.audioWorklet && window.AudioWorkletNode) {
    const definition =
      Concert.toString() +
      '\n' +
      `
      class GrandProcessor extends AudioWorkletProcessor {
        constructor(opts){
          super();this.unit=new Concert(opts.processorOptions.module,sampleRate,t=>this.port.postMessage([this.token,t]));
          this.port.onmessage=e=>{if(e.data[0]==='start')this.token=e.data[2];this.unit.command(e.data);};
        }
        process(inputs,outputs){this.unit.audio(outputs[0][0],outputs[0][1]);return true;}
      }
      registerProcessor('kudelma-piano',GrandProcessor);`;
    const url = 'data:text/javascript;charset=utf-8,' + encodeURIComponent(definition);
    try {
      await ctx.audioWorklet.addModule(url);
      const n = new AudioWorkletNode(ctx, 'kudelma-piano', {
        numberOfInputs: 0,
        numberOfOutputs: 1,
        outputChannelCount: [2],
        processorOptions: { module: compiled },
      });
      n.port.onmessage = (e) => syncPlay(e.data[0], e.data[1]);
      n.onprocessorerror = () => say('The audio engine stopped. Reopen this page to play.', 0);
      n.connect(volume);
      post = (m) => n.port.postMessage(m);
    } catch (error) {
      console.info('Using direct audio output', error);
    }
  }
  if (!post) {
    let token = 0;
    const engine = new Concert(compiled, ctx.sampleRate, (t) => syncPlay(token, t));
    const n = ctx.createScriptProcessor(1024, 0, 2);
    n.onaudioprocess = (e) =>
      engine.audio(e.outputBuffer.getChannelData(0), e.outputBuffer.getChannelData(1));
    n.connect(volume);
    post = (m) => {
      if (m[0] === 'start') token = m[2];
      engine.command(m);
    };
  }
  await running;
  transmit();
  const backlog = queue;
  queue = [];
  for (const m of backlog) post(m);
}
function startAudio() {
  if (!opening) {
    opening = connect().catch((err) => {
      say('Audio could not start. ' + err.message, 0);
      opening = null;
      post = null;
      queue = [];
      stopStudy();
      releaseAll();
    });
  } else if (ctx?.state !== 'running') ctx.resume().catch(() => say('Tap again to resume audio.'));
  return opening;
}
function fill(slider, value) {
  slider.value = value;
  const ratio = (+slider.value - +slider.min) / (+slider.max - +slider.min);
  slider.style.setProperty('--filled', ratio * 100 + '%');
}
function volume() {
  const m = $('master');
  fill(m, +m.value);
  const off = muted || +m.value === 0;
  set(8, off ? 0 : defaults.gain(+m.value / 100));
  $('mute')
    .querySelector('use')
    .setAttribute('href', off ? '#muted' : '#volume');
  $('mute').setAttribute('aria-pressed', String(off));
  $('mute').setAttribute('aria-label', off ? 'Unmute' : 'Mute');
  $('mute').title = off ? 'Unmute' : 'Mute';
  m.setAttribute('aria-valuetext', m.value + ' percent');
}
$('master').oninput = () => {
  muted = false;
  volume();
};
$('mute').onclick = () => {
  if (+$('master').value === 0) {
    $('master').value = 45;
    muted = false;
  } else muted = !muted;
  volume();
};
const dials = [
  [0, 'Lid', 'Open the lid for more projection'],
  [2, 'Hammer', 'Adjust the hardness of the felt'],
  [4, 'Resonance', 'Let other strings answer through the board'],
  [7, 'Room', 'Blend the stereo hall. Zero is dry.'],
];
const getProfile = () => profiles[model][+$('voice').value];
function dial(i, v) {
  const n = clamp(Math.round(v), 0, 100),
    g = $('g' + i),
    input = $('i' + i);
  input.value = n;
  $('out' + i).textContent = n + '%';
  input.setAttribute('aria-valuetext', n + ' percent');
  g.style.setProperty('--angle', -135 + n * 2.7 + 'deg');
  g.querySelector('.mark').setAttribute('stroke-dasharray', n + ' 100');
  set(i, n / (i === 7 ? 100 : 1));
}
function makeDials() {
  for (const [i, name, tip] of dials) {
    const holder = document.createElement('div');
    holder.className = 'dial';
    holder.innerHTML =
      '<div class="gauge" id="g' +
      i +
      '"><svg viewBox="0 0 100 100" aria-hidden="true"><path d="M19.6 80.4A43 43 0 1 1 80.4 80.4" stroke="#66706f" stroke-width="2.4" stroke-linecap="round"/><path class="mark" d="M19.6 80.4A43 43 0 1 1 80.4 80.4" stroke="#eac17c" stroke-width="3" stroke-linecap="round" pathLength="100"/></svg><div class="knob"><div class="needle"></div></div><input id="i' +
      i +
      '" type="range" min="0" max="100" step="1"><output id="out' +
      i +
      '" for="i' +
      i +
      '"></output></div><label for="i' +
      i +
      '">' +
      name +
      '</label>';
    holder.title = tip + ' · Drag vertically or use the arrow keys';
    $('dials').append(holder);
    const input = $('i' + i);
    input.oninput = () => dial(i, +input.value);
    let drag;
    input.onpointerdown = (e) => {
      if (e.button !== 0) return;
      e.preventDefault();
      input.focus({ preventScroll: true });
      input.setPointerCapture(e.pointerId);
      drag = { x: e.clientX, y: e.clientY, value: +input.value, id: e.pointerId };
    };
    input.onpointermove = (e) => {
      if (drag?.id !== e.pointerId) return;
      e.preventDefault();
      dial(i, drag.value + (drag.y - e.clientY + (e.clientX - drag.x) * 0.55) * (e.shiftKey ? 0.15 : 0.85));
    };
    input.onlostpointercapture = () => (drag = null);
    input.ondblclick = (e) => {
      e.preventDefault();
      dial(i, getProfile()[i] * (i === 7 ? 100 : 1));
    };
    input.onkeydown = (e) => {
      if (e.key === 'PageUp' || e.key === 'PageDown') {
        e.preventDefault();
        dial(i, +input.value + (e.key === 'PageUp' ? 10 : -10));
      }
    };
  }
}
function action(v) {
  set(5, v);
  fill($('action'), v);
  $('actionVal').textContent = v + '%';
}
function touch() {
  fill($('force'), +$('force').value);
  $('forceVal').textContent = $('force').value;
}
$('action').oninput = () => action(+$('action').value);
$('force').oninput = touch;
function applyProfile() {
  const p = getProfile();
  for (const [i] of dials) dial(i, p[i] * (i === 7 ? 100 : 1));
  action(p[5]);
  set(10, p[10]);
}
$('voice').onchange = applyProfile;
$('reset').onclick = () => {
  applyProfile();
  handSoft = 0;
  updatePedals();
  say('Voicing restored.', 1400);
};
let handPedal = 0,
  keyPedal = false,
  footPedal = 0,
  scorePedal = 0,
  handSoft = 0,
  footSoft = 0;
function updatePedals() {
  const live = Math.max(keyPedal ? 100 : 0, handPedal, footPedal);
  const pedal = Math.max(live, scorePedal),
    soft = Math.max(handSoft, footSoft);
  if (settings[1] !== live) set(1, live);
  if (settings[3] !== soft) set(3, soft);
  fill($('depth'), pedal);
  $('depthVal').textContent = Math.round(pedal) + '%';
  $('sustain').setAttribute('aria-pressed', String(pedal > 0));
  $('soft').setAttribute('aria-pressed', String(soft > 0));
  $('depth').setAttribute('aria-valuetext', Math.round(pedal) + ' percent');
}
$('depth').oninput = (e) => {
  handPedal = +e.target.value;
  updatePedals();
};
$('sustain').onclick = () => {
  handPedal = handPedal > 0 ? 0 : 100;
  updatePedals();
};
$('soft').onclick = () => {
  handSoft = handSoft > 0 ? 0 : 100;
  updatePedals();
};
const bright = new Map(),
  pressed = new Map(),
  track = new Set(),
  lights = new Map();
const keys = 'awsedftgyhujk',
  whites = [],
  black = (n) => [1, 3, 6, 8, 10].includes(n % 12);
for (let n = 21; n <= 108; ++n) if (!black(n)) whites.push(n);
let octave = 4,
  focus = 60,
  wide = innerWidth < 1000;
const bed = $('keyboard');
function light(n) {
  const down = bright.has(n) || track.has(n);
  const b = lights.get(n);
  if (b) {
    b.classList.toggle('on', down);
    b.setAttribute('aria-pressed', String(down));
  }
  $('wire' + n)?.classList.toggle('on', down);
  $('up' + n)?.classList.toggle('on', down);
}
function played(id, n, velocity) {
  if (n < 21 || n > 108) return;
  const held = pressed.get(id);
  if (held) letgo(id);
  startAudio();
  const stamp = performance.now();
  pressed.set(id, { n, stamp });
  const old = bright.get(n);
  bright.set(n, { count: (old?.count || 0) + 1, stamp, velocity });
  send('note', n, clamp(velocity, 0.01));
  light(n);
}
function letgo(id) {
  const held = pressed.get(id);
  if (!held) return;
  const n = held.n;
  pressed.delete(id);
  const note = bright.get(n);
  if (!note || --note.count > 0) return;
  bright.delete(n);
  light(n);
  const done = () => {
    if (!bright.has(n)) send('note', n, 0);
  };
  if (performance.now() - note.stamp < 28 || !post) {
    Promise.resolve(opening).then(() => setTimeout(done, 30));
  } else done();
}
function releaseAll(prefix = '') {
  for (const k of [...pressed.keys()]) if (k.startsWith(prefix)) letgo(k);
}
function draw() {
  const active = bed.contains(document.activeElement);
  bed.replaceChildren();
  lights.clear();
  const total = wide ? clamp(Math.floor(bed.clientWidth / (innerWidth < 700 ? 26 : 37)), 10, 38) : 52;
  const root = (octave + 1) * 12;
  const start = clamp(whites.indexOf(root) - Math.floor((total - 8) / 2), 0, 52 - total);
  const spacing = 100 / total;
  const first = whites[start],
    last = whites[start + total - 1];
  if (focus < first || focus > last) focus = root;
  let index = 0;
  for (let n = first; n <= last; ++n) {
    const dark = black(n),
      k = document.createElement('button');
    k.className = 'key ' + (dark ? 'black' : 'white');
    k.type = 'button';
    k.setAttribute('aria-label', label(n));
    k.title = label(n);
    k.dataset.note = n;
    k.tabIndex = n === focus ? 0 : -1;
    const w = dark ? 0.62 : 1;
    const move = dark ? ([1, 6].includes(n % 12) ? -0.07 : [3, 10].includes(n % 12) ? 0.07 : 0) : 0;
    k.style.left = (index - (dark ? w / 2 : 0) + move) * spacing + '%';
    k.style.width = dark ? w * spacing + '%' : 'calc(' + spacing + '% - 1px)';
    if (!dark) index++;
    const letter = keys[n - root];
    if (letter && $('letters').checked) {
      const l = document.createElement('span');
      l.className = 'letter';
      l.textContent = letter.toUpperCase();
      k.append(l);
    }
    const size = bed.clientWidth / total;
    if ((n % 12 === 0 && size > 13) || ($('names').checked && size >= (dark ? 31 : 17))) {
      const l = document.createElement('span');
      l.className = 'pitch';
      l.textContent = label(n);
      k.append(l);
    }
    k.onfocus = () => {
      const p = lights.get(focus);
      if (p) p.tabIndex = -1;
      focus = n;
      k.tabIndex = 0;
    };
    k.onkeydown = (e) => {
      const jump = {
        ArrowLeft: -1,
        ArrowRight: 1,
        ArrowUp: 12,
        ArrowDown: -12,
        Home: first - n,
        End: last - n,
      }[e.key];
      if (jump !== undefined) {
        e.preventDefault();
        letgo('button');
        const goal = clamp(n + jump, 21, 108);
        if (!lights.has(goal)) {
          octave = clamp(Math.floor(goal / 12) - 1, 1, 7);
          focus = goal;
          draw();
        }
        lights.get(goal)?.focus({ preventScroll: true });
      } else if (e.key === 'Enter') {
        e.preventDefault();
        if (!e.repeat) played('button', n, +$('force').value / 127);
      }
    };
    k.onkeyup = (e) => {
      if (e.key === 'Enter') {
        e.preventDefault();
        letgo('button');
      }
    };
    k.onblur = () => letgo('button');
    k.onclick = (e) => {
      if (e.detail === 0 && !e.pointerType) {
        played('activate', n, +$('force').value / 127);
        setTimeout(() => letgo('activate'), 410);
      }
    };
    bed.append(k);
    lights.set(n, k);
    light(n);
  }
  $('oct').textContent = octave;
  $('lower').disabled = octave === 1;
  $('higher').disabled = octave === 7;
  const hint = wide ? 'All 88 keys' : 'Wider keys';
  $('zoom').querySelector('span').textContent = hint;
  $('zoom').setAttribute('aria-label', hint);
  $('zoom').title = hint;
  if (active) lights.get(focus)?.focus({ preventScroll: true });
}
function transpose(n) {
  octave = clamp(octave + n, 1, 7);
  focus = (octave + 1) * 12;
  draw();
}
$('lower').onclick = () => transpose(-1);
$('higher').onclick = () => transpose(1);
$('zoom').onclick = () => {
  wide = !wide;
  draw();
};
$('letters').oninput = draw;
$('names').oninput = draw;
const pointer = (e) => {
  const id = 'ptr' + e.pointerId;
  const btn = document.elementFromPoint(e.clientX, e.clientY)?.closest('button[data-note]');
  if (!btn) {
    letgo(id);
    return;
  }
  const n = +btn.dataset.note;
  if (pressed.get(id)?.n === n) return;
  const r = btn.getBoundingClientRect();
  const touch = clamp((e.clientY - r.top) / r.height);
  played(id, n, 0.31 + touch * 0.61);
};
bed.onpointerdown = (e) => {
  if (e.button) return;
  e.preventDefault();
  bed.setPointerCapture(e.pointerId);
  pointer(e);
};
bed.onpointermove = (e) => {
  if (bed.hasPointerCapture(e.pointerId)) pointer(e);
};
bed.onpointerup = bed.onpointercancel = bed.onlostpointercapture = (e) => letgo('ptr' + e.pointerId);
const resize = new ResizeObserver(() => draw());
resize.observe(bed);
let playing = false,
  cursor = 0;
const study = () => studies[$('piece').selectedIndex];
function updateStudy(seconds) {
  const piece = $('piece'),
    name = piece.options[piece.selectedIndex].text;
  const length = study().at(-1)[0],
    button = $('perform');
  $('seconds').textContent = timecode(seconds);
  $('length').textContent = timecode(length);
  $('meter').style.width = 100 * clamp(seconds / length) + '%';
  button.querySelector('use').setAttribute('href', playing ? '#stopicon' : '#playicon');
  button.title = (playing ? 'Stop ' : 'Play ') + name;
  button.setAttribute('aria-label', button.title);
}
function stopStudy() {
  playing = false;
  cursor = 0;
  serial++;
  for (const n of [...track]) {
    track.delete(n);
    light(n);
  }
  scorePedal = 0;
  updatePedals();
  updateStudy(0);
}
function syncPlay(token, t) {
  if (token !== serial || !playing) return;
  if (t < 0) {
    stopStudy();
    return;
  }
  const list = study();
  while (cursor < list.length && list[cursor][0] <= t) {
    const [, type, key, value] = list[cursor++];
    if (!type) {
      if (value) track.add(key);
      else track.delete(key);
      light(key);
    } else if (key === 1) {
      scorePedal = value;
      updatePedals();
    }
  }
  $('seconds').textContent = timecode(t);
  $('meter').style.width = 100 * clamp(t / list.at(-1)[0]) + '%';
}
function begin() {
  startAudio();
  playing = true;
  cursor = 0;
  updateStudy(0);
  send('start', study(), ++serial);
}
$('perform').onclick = () => {
  if (playing) {
    stopStudy();
    send('stop');
  } else begin();
};
$('piece').onchange = () => {
  const replay = playing;
  stopStudy();
  if (replay) {
    send('stop');
    begin();
  }
};
function silence() {
  releaseAll();
  expression.clear();
  keyPedal = false;
  handPedal = footPedal = handSoft = footSoft = 0;
  stopStudy();
  set(9, 0);
  set(12, 0);
  send('panic');
}
$('panic').onclick = silence;
function choose(instrument) {
  if (model === instrument) return;
  const replay = playing;
  const down = [...bright.keys()];
  stopStudy();
  send('panic');
  model = instrument;
  set(11, model);
  document.body.classList.toggle('upright', !!model);
  $('grand').setAttribute('aria-pressed', String(!model));
  $('upright').setAttribute('aria-pressed', String(!!model));
  $('first').textContent = model ? 'Upright' : 'Concert';
  $('second').textContent = model ? 'Piano' : 'Grand';
  $('case').setAttribute('aria-label', model ? 'Upright piano' : 'Concert grand piano');
  $('soft').textContent = model ? 'Soft pedal' : 'Una corda';
  $('soft').title = model ? 'Shorten the hammer travel' : 'Shift the hammers onto softer felt';
  $('how').querySelector('h2').textContent = model ? 'Playing the upright' : 'Playing the grand';
  applyProfile();
  send('control', 1, settings[1]);
  send('control', 9, settings[9]);
  for (const n of down) send('note', n, bright.get(n).velocity);
  send('control', 12, settings[12] || 0);
  if (replay) begin();
}
$('upright').onclick = () => choose(1);
$('grand').onclick = () => choose(0);
function releaseKeys() {
  releaseAll('kbd');
  releaseAll('ptr');
  releaseAll('button');
  keyPedal = false;
  updatePedals();
}
for (const [id, panel] of [
  ['guide', 'how'],
  ['settings', 'touch'],
]) {
  const modal = $(panel);
  $(id).onclick = () => {
    releaseKeys();
    modal.showModal();
  };
  modal.querySelector('.close').onclick = () => modal.close();
  modal.onclick = (e) => {
    if (e.target !== modal) return;
    const r = modal.getBoundingClientRect();
    if (e.clientX < r.left || e.clientX > r.right || e.clientY < r.top || e.clientY > r.bottom) modal.close();
  };
}
let navigation = false;
window.addEventListener('pointerdown', () => (navigation = false), true);
window.addEventListener('keydown', (e) => {
  if (e.key === 'Tab') navigation = true;
  if (e.ctrlKey || e.altKey || e.metaKey || e.isComposing || $('how').open || $('touch').open) return;
  if (e.key === 'Escape') {
    e.preventDefault();
    silence();
    return;
  }
  if (e.key === ' ') {
    if (navigation && e.target.matches('button:not(.key),select')) return;
    e.preventDefault();
    keyPedal = true;
    updatePedals();
    return;
  }
  if (navigation && e.target.matches('select')) return;
  const char = e.key.toLowerCase(),
    i = keys.indexOf(char);
  if (i >= 0 && char.length === 1) {
    e.preventDefault();
    if (!e.repeat)
      played(
        'kbd' + char,
        (octave + 1) * 12 + i,
        Math.min(127, +$('force').value + (e.shiftKey ? 28 : 0)) / 127,
      );
  } else if (char === 'z' || char === 'x') {
    e.preventDefault();
    if (!e.repeat) transpose(char === 'z' ? -1 : 1);
  }
});
window.addEventListener('keyup', (e) => {
  if (e.key === ' ' && keyPedal) {
    e.preventDefault();
    keyPedal = false;
    updatePedals();
  }
  letgo('kbd' + e.key.toLowerCase());
});
window.addEventListener('blur', releaseKeys);
document.addEventListener('visibilitychange', () => {
  if (document.hidden) releaseKeys();
});
let midi,
  connected = false;
const ports = new Map(),
  expression = new Map();
function controllers() {
  let depth = 0,
    soft = 0,
    bend = 0,
    capture = 0;
  for (const port of expression.values()) {
    depth = Math.max(depth, port.depth);
    soft = Math.max(soft, port.soft);
    bend = port.bend;
    capture = Math.max(capture, port.capture);
  }
  footPedal = depth;
  footSoft = soft;
  updatePedals();
  if (settings[9] !== bend) set(9, bend);
  if (settings[12] !== capture) set(12, capture);
}
function inputMessage(id, e) {
  const [status, key, v] = e.data,
    ch = status & 15,
    type = status & 240,
    src = 'midi' + id + '|' + ch + '|';
  if (type === 144 && v > 0) {
    played(src + key, key, v / 127);
    return;
  }
  if (type === 128 || type === 144) {
    letgo(src + key);
    return;
  }
  if (type === 176 && (key === 120 || key === 123)) {
    silence();
    return;
  }
  if (type !== 224 && (type !== 176 || ![64, 66, 67, 121].includes(key))) return;
  const port = expression.get(src) || { depth: 0, soft: 0, bend: 0, capture: 0 };
  if (type === 224) port.bend = ((v << 7) + key - 8192) / 4096;
  else if (key === 64) port.depth = (100 * v) / 127;
  else if (key === 66) port.capture = +(v >= 64);
  else if (key === 67) port.soft = (100 * v) / 127;
  else port.depth = port.soft = port.bend = port.capture = 0;
  expression.delete(src);
  expression.set(src, port);
  controllers();
}
function inputs() {
  const wanted = new Map();
  if (connected)
    for (const port of midi.inputs.values()) {
      if (port.state !== 'disconnected') wanted.set(port.id, port);
    }
  for (const [id, port] of ports)
    if (wanted.get(id) !== port) {
      port.onmidimessage = null;
      ports.delete(id);
      releaseAll('midi' + id + '|');
      for (const src of expression.keys()) if (src.startsWith('midi' + id + '|')) expression.delete(src);
      controllers();
    }
  for (const [id, port] of wanted)
    if (!ports.has(id)) {
      ports.set(id, port);
      port.onmidimessage = (e) => inputMessage(id, e);
    }
  $('midi').setAttribute('aria-pressed', String(connected));
  $('midi').title = connected ? 'Disconnect MIDI' : 'Connect a MIDI keyboard';
  $('midi').setAttribute('aria-label', $('midi').title);
  say(
    !connected
      ? 'MIDI off.'
      : ports.size
        ? 'MIDI connected · ' + [...ports.values()].map((p) => p.name || 'Keyboard').join(' · ')
        : 'MIDI on. Waiting for a keyboard.',
  );
}
$('midi').onclick = async () => {
  if (connected) {
    connected = false;
    midi.onstatechange = null;
    inputs();
    return;
  }
  if (!navigator.requestMIDIAccess) {
    say('MIDI needs a compatible browser such as Chrome. The typing keys still work.', 6500);
    return;
  }
  startAudio();
  $('midi').disabled = true;
  try {
    midi = await navigator.requestMIDIAccess({ sysex: false });
    connected = true;
    midi.onstatechange = inputs;
    inputs();
  } catch (error) {
    say('MIDI is unavailable. Check your browser’s MIDI permission.', 6000);
  } finally {
    $('midi').disabled = false;
  }
};
makeDials();
applyProfile();
volume();
touch();
updatePedals();
draw();
updateStudy(0);
