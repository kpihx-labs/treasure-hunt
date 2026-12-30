// Short synthesized sound effects. No recording or music is loaded.
let context, master, noise, ambient;
const samples = new Map();
let muted = false;
try { muted = localStorage.getItem('treasure-hunt-muted') === 'true'; } catch {}

export function soundControl(button) {
  function update() {
    button.textContent = muted ? 'Sound off' : 'Sound on';
    button.setAttribute('aria-pressed',String(muted));
  }
  update();
  button.onclick = () => {
    muted = !muted;
    if (muted) for (const sample of samples.values()) sample.pause();
    if (ambient) {
      if (muted) ambient.pause();
      else void ambient.play().catch(() => {});
    }
    if (master) master.gain.setTargetAtTime(muted ? 0 : .55, context.currentTime, .02);
    try { localStorage.setItem('treasure-hunt-muted',String(muted)); } catch {}
    update();
    cue('step');
  };
}

export function ambience(path) {
  const url = path ? new URL(path,location.href).href : '';
  if (ambient?.src === url) return;
  ambient?.pause();
  ambient = url ? new Audio(url) : null;
  if (ambient) {
    ambient.loop = true;
    ambient.volume = .18;
  }
}

export function cue(kind, theme) {
  if (muted) return;
  if (ambient?.paused) void ambient.play().catch(() => {});
  const path = theme?.cues[kind];
  if (path) {
    if (!samples.has(path)) samples.set(path,new Audio(new URL(path,location.href)));
    const sample = samples.get(path);
    sample.currentTime = 0;
    sample.volume = .55;
    void sample.play().catch(() => cue(kind));
    return;
  }
  const AudioEngine = globalThis.AudioContext ?? globalThis.webkitAudioContext;
  if (!AudioEngine) return;
  if (!context) {
    context = new AudioEngine();
    master = context.createGain();
    master.gain.value = .55;
    master.connect(context.destination);
    noise = context.createBuffer(1, context.sampleRate, context.sampleRate);
    const data = noise.getChannelData(0);
    for (let i=0;i<data.length;i++) data[i] = Math.random()*2-1;
  }
  if (context.state === 'suspended') void context.resume().catch(() => {});
  const now = context.currentTime;
  const profiles = {
    step:[75,.055,.06], dig:[760,.18,.18], blast:[105,.46,.32],
    danger:[310,.25,.28], map:[1400,.15,.08]
  };
  if (kind in profiles) {
    const [frequency,duration,volume] = profiles[kind];
    const hit = context.createBufferSource();
    hit.buffer = noise;
    const filter = context.createBiquadFilter();
    filter.type = 'lowpass';
    filter.frequency.setValueAtTime(frequency*2,now);
    filter.frequency.exponentialRampToValueAtTime(frequency,now+duration);
    const envelope = context.createGain();
    envelope.gain.setValueAtTime(volume,now);
    envelope.gain.exponentialRampToValueAtTime(.001,now+duration);
    hit.connect(filter).connect(envelope).connect(master);
    hit.start(now,Math.random()*.4,duration);
    return;
  }
  const tone = context.createOscillator();
  const envelope = context.createGain();
  const frequency = kind === 'loot' ? [640,1180] : [220,510];
  tone.frequency.setValueAtTime(frequency[0],now);
  tone.frequency.exponentialRampToValueAtTime(frequency[1], now+.075);
  envelope.gain.setValueAtTime(.0001,now);
  envelope.gain.exponentialRampToValueAtTime(.13,now+.017);
  envelope.gain.exponentialRampToValueAtTime(.0001,now+.24);
  tone.connect(envelope).connect(master);
  tone.start(now);
  tone.stop(now+.24);
}
