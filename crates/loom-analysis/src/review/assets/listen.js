// The only media sources are embedded WAVs. Labels always enter the DOM as text.
"use strict";
const byId = id => document.getElementById(id);
const {run, cases} = JSON.parse(byId("data").textContent);
const palette = ["#00736b", "#984200", "#5641b6", "#9d2252", "#2f5c99", "#5a6516"];
const node = (tag, text) => {
    const n = document.createElement(tag);
    if (text !== undefined) n.textContent = text;
    return n;
};
const track = (tag, i, name) => {
    const n = node(tag, name);
    n.className = "track";
    n.style.setProperty("--ink", palette[i]);
    return n;
};
const fmt = x => Number.isFinite(x) ? x.toFixed(2) : "–";
let item, active, selected, queue, masked, from, until, position, cueTimer;
const statusLine = byId("status");
const slider = byId("progress");

function table(id, headings, values, bars = false) {
    const table = node("table");
    const head = table.createTHead().insertRow();
    for (const h of ["Track", ...headings]) head.append(node("th", h));
    const max = Math.max(15, ...values.flat().filter(Number.isFinite));
    const body = table.createTBody();
    values.forEach((v, i) => {
        const row = body.insertRow();
        row.append(track("th", i, item.tracks[i].label));
        for (const x of v) {
            const cell = row.insertCell();
            cell.textContent = fmt(x);
            if (bars && Number.isFinite(x)) {
                const bar = node("div");
                bar.className = "bar";
                const fill = node("div");
                fill.style.setProperty("--ink", palette[i]);
                fill.style.width = 100*x/max+"%";
                bar.append(fill);
                cell.append(bar);
            }
        }
    });
    byId(id).replaceChildren(table);
    return max;
}

function plot(key, caption) {
    const series = item.tracks.map(t => t[key]);
    if (!series.some(s => s?.length)) return;
    const width = Math.max(...series.map(s => s.length));
    const extent = key === "level_db" ? width/100 : 12;
    const canvas = node("canvas");
    canvas.width = 920;
    canvas.height = 402;
    canvas.setAttribute("aria-label", caption + ". Values in report.json");
    canvas.setAttribute("role", "img");
    const g = canvas.getContext("2d");
    g.font = "24px system-ui";
    g.fillStyle = "#42514c";
    for (let k=0; k<=4; k++) {
        const y = 30 + 79*k;
        g.fillText(String(-20*k), 0, y+7);
        g.fillText(String(+(extent*k/4).toFixed(2)), 51+198*k, 386);
        g.fillRect(60,y,810,1);
    }
    series.forEach((s,i) => {
        g.strokeStyle = palette[i];
        g.lineWidth = 3;
        g.setLineDash(i ? [6*i,5] : []);
        g.beginPath();
        s.forEach((v,k) => g.lineTo(60+810*k/width, 30-3.95*Math.min(0,Math.max(-80,v))));
        g.stroke();
    });
    const panel = node("div");
    panel.append(node("h3",caption),canvas);
    byId("plots").append(panel);
}

// One column per measured interval. Missing windows break the line.
// All measurements and window boundaries come from the Rust report.
function bandPlot(values, labels, key, band) {
    const canvas = node("canvas");
    canvas.width = 1420;
    canvas.height = 330;
    canvas.setAttribute("role","img");
    canvas.setAttribute("aria-label", "Selected band over time. Values in the following table.");
    const g = canvas.getContext("2d");
    const [low, high] = key === "level_db" ? [-80,20] :
        key.endsWith("_percent") ? [0,100] :
        key === "above_median_db" ? [0,140] : [band.low_hz,band.high_hz];
    const x = k => 115 + (k+0.5)*1290/labels.length;
    const y = v => 260-230*(v-low)/(high-low);
    g.font = "22px system-ui";
    g.fillStyle = "#42514c";
    g.textAlign="right";
    for (let k=0; k<=4; k++) {
        const v=low+(high-low)*k/4;
        g.fillText(String(Math.round(v)), 100, y(v)+7);
        g.fillRect(115,y(v),1290,1);
    }
    g.textAlign="center";
    labels.forEach((s,k)=>g.fillText(s,x(k),306));
    values.forEach((row,i)=>{
        g.fillStyle=g.strokeStyle=palette[i];
        g.lineWidth=4;
        g.setLineDash(i ? [6*i,5] : []);
        g.beginPath();
        row.forEach((v,k)=>{
            if (!Number.isFinite(v)) return;
            const px=x(k), py=y(Math.max(low,Math.min(v,high)));
            if (Number.isFinite(row[k-1])) g.lineTo(px,py);
            else g.moveTo(px,py);
            g.fillRect(px-5,py-5,10,10);
        });
        g.stroke();
    });
    byId("bandPlot").replaceChildren(canvas);
}

function showBand() {
    const tracks = item.tracks.map(t=>t.envelope);
    const index = byId("band").selectedIndex;
    const key = byId("measure").value;
    const bands = tracks.map(e=>e?.bands[index]);
    const windows = tracks.map(e=>e?.windows.filter(w=>w.part==="fixed") || []);
    const longest = windows.reduce((a,b)=>a.length>b.length ? a:b);
    const labels = longest.map(w=>w.from_ms+"–"+w.to_ms);
    const values = windows.map(row=>labels.map((_,k)=>row[k]?.readings[index]?.[key]));
    byId("bandNote").textContent = "Columns show intervals in ms. Each has the same width on the page. " +
        (key==="level_db" ? "The chart spans −80 to +20 dB." :
        key==="share_percent" ? "This band's share of all power in the same window. Check Level to see how loud that window is." :
        key==="spread_percent" ? "The effective share of bins carrying the power in this band. A few strong tones give a small share. Compare tracks in the same interval." :
        "Each peak is the strongest bin. A large gap above the median can indicate an isolated tone. Compare tracks in the same interval. Longer windows resolve more peaks.");
    bandPlot(values, labels, key, bands.find(Boolean));
    table("bandTable",labels,values);
    table("bandTimes",["Window ms","Peak ms","Fall 10 dB · ms","Fall 20 dB · ms"],
        bands.map(b=>[b?.width_ms,b?.peak_ms,b?.fall_10_ms,b?.fall_20_ms]));
    table("parts",["Attack dB","Body starts ms","Body dB","Tail starts ms","Tail dB"],
        tracks.map(e=>{
            const part = name => e?.windows.find(w=>w.part===name);
            const level = name => part(name)?.readings[index]?.level_db;
            return [level("attack"),part("body")?.from_ms,level("body"),part("tail")?.from_ms,level("tail")];
        }));
}

function envelopes() {
    const e = item.tracks.find(t=>t.envelope)?.envelope;
    byId("envelopes").hidden=!e;
    if (!e) return;
    const select=byId("band");
    const previous=select.selectedIndex;
    select.replaceChildren(...e.bands.map(b=>{
        const m=b.multiples;
        if (!m) return new Option(b.low_hz+"–"+b.high_hz+" Hz");
        const range=m.first===m.last ? m.first : m.first+"–"+m.last;
        return new Option(range+" × note ("+b.low_hz.toFixed(1)+"–"+b.high_hz.toFixed(1)+" Hz)");
    }));
    select.selectedIndex=previous<0 || previous>=e.bands.length ? 5 : previous;
    select.onchange=byId("measure").onchange=showBand;
    showBand();
}

function showCharts() {
    envelopes();
    byId("movement").hidden = !item.hz;
    if (item.hz) {
        const max = table("motion",["Level","H2","H3","H4","H5","H6"],
            item.tracks.map(t => t.motion.span_db || Array(6).fill(null)), true);
        byId("reasons").textContent = ["Bars span 0 to "+fmt(max)+" dB.",
            ...item.tracks.filter(t => t.motion.reason).map(t => t.label+" · "+t.motion.reason)].join(" ");
    }
    byId("plots").replaceChildren();
    plot("level_db","10 ms RMS · dBFS vs seconds");
    plot("attack","Attack · peak dB vs kHz");
    plot("body","Body · peak dB vs kHz");
    table("levels",["Peak","RMS dBFS","Onset ms","Gain dB","Gap dB"],
        item.tracks.map(t => [t.peak,t.rms_dbfs,t.onset/48,t.gain_db,t.source.gap?.mean]));
    table("texture",["Attack ms","Bright attack Hz","Bright body Hz","Noise attack dB","Noise body dB","Hits /s","Uneven","Waver Hz","Waver dB"],
        item.tracks.map(t => { const x = t.texture || {}; return [x.attack_ms,x.attack_brightness_hz,x.body_brightness_hz,
            x.attack_flatness_db,x.body_flatness_db,x.hits_per_second,x.hit_unevenness,x.waver_hz,x.waver_db]; }));
    byId("details").textContent = JSON.stringify(item.tracks.map(t => t.source),null,2);
}

function stop() {
    clearInterval(cueTimer);
    queue = [];
    if (active) {
        active.onended = active.ontimeupdate = active.onloadedmetadata = null;
        active.pause();
    }
    active = null;
    byId("play").textContent = "Play";
    position = from;
    slider.value = position;
}

function play(i, start=from) {
    const remaining = queue;
    stop();
    queue = remaining;
    selected = i;
    const t = item.tracks[i];
    const player = active = byId("clip"+t.media);
    const label = masked ? (i===masked[0] ? "A" : "B") : t.label;
    statusLine.textContent = "Playing "+label;
    function finish() {
        if (queue.length) play(queue.shift());
        else if (byId("loop").checked) play(i);
        else {stop(); statusLine.textContent = "Finished "+label;}
    }
    player.onended = finish;
    function update() {
        if (active !== player || !player.readyState) return;
        position = player.currentTime;
        slider.value = position;
        byId("time").textContent = fmt(position)+" / "+fmt(player.duration)+" s";
        if (until && !player.paused && position>=until) finish();
    }
    player.ontimeupdate = update;
    // Browser timeupdate can arrive a quarter second past a short cue.
    // Wait until after the seek so a previous playhead cannot end this cue.

    const seek = () => {
        player.onloadedmetadata = null;
        slider.max = player.duration;
        player.currentTime = start < player.duration ? start : 0;
        if (until) cueTimer = setInterval(update, 20);
    };
    if (player.readyState) seek();
    else player.onloadedmetadata = seek;
    byId("play").textContent = "Pause";
    player.play().catch(error => {
        if(error.name==="AbortError") return;
        if (active===player && player.paused) {
            statusLine.textContent = "Playback unavailable. Select a track to try again.";
            stop();
        }
    });
}

function choose(i) {
    queue = [];
    play(i);
}

function mask(order) {
    masked = order;
    for (const id of ["choices","charts","sequence","shuffle","pair","note","time"]) byId(id).hidden=!!order;
    byId("blind").hidden=!order;
}

function select() {
    from = 0;
    until = 0;
    selected = 0;
    stop();
    mask(null);
    item=cases[Number(byId("pick").value)];
    byId("title").textContent = item.title;
    byId("time").textContent = "";
    statusLine.textContent = "";
    byId("note").textContent = item.note;
    byId("shuffle").disabled=item.tracks.length<2;
    byId("sequence").disabled=item.tracks.length<2;
    for (const id of ["first","second"]) {
        byId(id).replaceChildren(...item.tracks.map((t,i)=>new Option(t.label,String(i))));
    }
    byId("first").selectedIndex=item.tracks.length>2 ? 1:0;
    byId("second").selectedIndex=item.tracks.length>2 ? 2:1;
    byId("pair").hidden=item.tracks.length<2;
    byId("choices").replaceChildren(...item.tracks.map((t,i) => {
        const b=track("button",i,t.label);
        b.onclick=()=>choose(i);
        return b;
    }));
    byId("gain").textContent=item.match
        ? "Matched over "+fmt(item.match)+" s. Sound starts at "+fmt(item.origin)+" s. Plots start at onset. Each spectrum uses its own peak. Attack and body windows are "+(item.bar?"0–40 and 40–200 ms.":"0–80 and 180–550 ms.")
        : "Linked gain. Original timing. Use the same monitor level across versions.";
    const cues=byId("cues");
    cues.replaceChildren();
    if (item.cues.length) for (const [label,a,b] of [["Full",0,0],...item.cues]) {
        const button=node("button",label);
        button.onclick=()=>{
            from=a; until=b;
            for (const n of cues.children) n.setAttribute("aria-pressed",String(n===button));
            choose(selected);
        };
        cues.append(button);
    }
    showCharts();
}
function group() {
    const options=[];
    cases.forEach((c,i)=>{
        if(c.group===byId("group").value) options.push(new Option(c.title,String(i)));
    });
    byId("pick").replaceChildren(...options);
    select();
}
const version = r => r.commit + (r.dirty ? " (local changes)" : "");
byId("build").textContent=[run.command,version(run.revision),run.against && "previous " + version(run.against),...(run.skipped || [])].filter(Boolean).join(" · ");
for (const name of new Set(cases.map(c=>c.group))) byId("group").add(new Option(name,name));
byId("group").onchange=group;
byId("pick").onchange=select;
for(const [id,delta] of [["prev",-1],["next",1]]) byId(id).onclick=()=>{
    const pick=byId("pick");
    pick.selectedIndex=(pick.selectedIndex+delta+pick.length)%pick.length;
    select();
};
byId("stop").onclick=()=>{stop(); statusLine.textContent="Stopped";};
byId("play").onclick=()=>{
    if(active && !active.paused) {
        position=active.currentTime;
        active.pause();
        byId("play").textContent="Resume";
        statusLine.textContent="Paused";
    } else play(selected,position);
};
slider.oninput=()=>{
    position=Number(slider.value);
    if(active) active.currentTime=position;
};
byId("sequence").onclick=()=>{
    queue=item.tracks.slice(1).map((_,i)=>i+1);
    play(0);
};
byId("shuffle").onclick=()=>{
    stop();
    const keys=[Number(byId("first").value),Number(byId("second").value)];
    if (keys[0]===keys[1]) {statusLine.textContent="Choose two different versions."; return;}
    if(Math.random()<.5) keys.reverse();
    mask(keys);
    selected=keys[0];
    statusLine.textContent="Listen to A and B in either order.";
};
byId("a").onclick=()=>choose(masked[0]);
byId("b").onclick=()=>choose(masked[1]);
byId("reveal").onclick=()=>{
    stop();
    statusLine.textContent="A = "+item.tracks[masked[0]].label+" · B = "+item.tracks[masked[1]].label;
    mask(null);
};
group();
