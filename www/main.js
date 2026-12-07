import init, { Sandbox, element_names, element_swatch } from './pkg/sandpit_web.js';

const WIDTH = 320;
const HEIGHT = 200;
const TICK = 1000 / 60;

const tools = [
  { name: 'sand', key: '1' },
  { name: 'water', key: '2' },
  { name: 'oil', key: '3' },
  { name: 'stone', key: '4' },
  { name: 'wood', key: '5' },
  { name: 'fire', key: '6' },
  { name: 'lava', key: '7' },
  { name: 'ice', key: '8' },
  { name: 'plant', key: '9' },
  { name: 'acid', key: '0' },
  { name: 'smoke', key: '-' },
  { name: 'steam', key: '=' },
  { name: 'gunpowder', key: 'g' },
  { name: 'wind', key: 'w' },
  { name: 'eraser', key: 'e' },
];

const wasm = await init();
const sandbox = new Sandbox(WIDTH, HEIGHT, crypto.getRandomValues(new Uint32Array(1))[0]);
const elementIds = new Map(element_names().map((name, id) => [name, id]));
elementIds.set('eraser', elementIds.get('empty'));

const swatches = { wind: '#7d8b96', eraser: 'transparent' };

const stage = document.getElementById('stage');
const canvas = document.getElementById('screen');
const context = canvas.getContext('2d');
const status = document.getElementById('status');
const pauseButton = document.getElementById('pause');

let tool = tools[0];
let brush = 4;
let paused = false;
let stroke = null;
let hover = null;

for (const t of tools) {
  const button = document.createElement('button');
  const swatch = document.createElement('span');
  const key = document.createElement('kbd');
  swatch.className = 'swatch';
  swatch.style.background = swatches[t.name] ?? element_swatch(elementIds.get(t.name));
  key.textContent = t.key;
  button.append(swatch, t.name, key);
  button.addEventListener('click', () => pick(t));
  t.button = button;
  document.getElementById('tools').append(button);
}
pick(tool);

function pick(next) {
  tool.button.classList.remove('on');
  tool = next;
  tool.button.classList.add('on');
}

function resizeBrush(by) {
  brush = Math.min(40, Math.max(1, brush + by));
  showStatus();
}

function togglePause() {
  paused = !paused;
  pauseButton.classList.toggle('on', paused);
  showStatus();
}

let fps = 0;
let notice = '';
let noticeTimer = 0;

function showStatus() {
  const state = paused ? '  paused' : '';
  const extra = notice ? `\n${notice}` : '';
  status.textContent = `${fps} fps  ${sandbox.particle_count()} particles\nbrush ${brush}${state}${extra}`;
}

function tell(message) {
  notice = message;
  clearTimeout(noticeTimer);
  noticeTimer = setTimeout(() => {
    notice = '';
    showStatus();
  }, 3000);
  showStatus();
}

async function squeeze(bytes, stream) {
  return new Uint8Array(await new Response(new Blob([bytes]).stream().pipeThrough(stream)).arrayBuffer());
}

function toBase64Url(bytes) {
  let text = '';
  for (const byte of bytes) text += String.fromCharCode(byte);
  return btoa(text).replaceAll('+', '-').replaceAll('/', '_').replace(/=+$/, '');
}

function fromBase64Url(code) {
  const text = atob(code.replaceAll('-', '+').replaceAll('_', '/'));
  return Uint8Array.from(text, (c) => c.charCodeAt(0));
}

async function share() {
  const packed = await squeeze(sandbox.save(), new CompressionStream('deflate-raw'));
  history.replaceState(null, '', `#${toBase64Url(packed)}`);
  try {
    await navigator.clipboard.writeText(location.href);
    tell('link copied');
  } catch {
    tell('link is in the address bar');
  }
}

async function loadFromLink() {
  const code = location.hash.slice(1);
  if (!code) return;
  try {
    sandbox.load(await squeeze(fromBase64Url(code), new DecompressionStream('deflate-raw')));
  } catch {
    tell("couldn't read that link");
  }
}

function fit() {
  const style = getComputedStyle(stage);
  const width = stage.clientWidth - parseFloat(style.paddingLeft) - parseFloat(style.paddingRight);
  const height = stage.clientHeight - parseFloat(style.paddingTop) - parseFloat(style.paddingBottom);
  const room = Math.min(width / WIDTH, height / HEIGHT);
  const ratio = window.devicePixelRatio || 1;
  const scale = ratio >= 2 || room < 1 ? room : Math.floor(room * ratio) / ratio;
  canvas.style.width = `${WIDTH * scale}px`;
  canvas.style.height = `${HEIGHT * scale}px`;
}

function fitPortrait() {
  if (getComputedStyle(document.querySelector('main')).flexDirection === 'column') {
    stage.style.height = `${(window.innerWidth * HEIGHT) / WIDTH + 16}px`;
  } else {
    stage.style.height = '';
  }
  fit();
}

new ResizeObserver(fitPortrait).observe(document.body);

function toGrid(event) {
  const rect = canvas.getBoundingClientRect();
  return {
    x: Math.floor(((event.clientX - rect.left) * WIDTH) / rect.width),
    y: Math.floor(((event.clientY - rect.top) * HEIGHT) / rect.height),
  };
}

canvas.addEventListener('pointerdown', (event) => {
  if (stroke) return;
  canvas.setPointerCapture(event.pointerId);
  const at = toGrid(event);
  stroke = { id: event.pointerId, from: at, to: at };
});

canvas.addEventListener('pointermove', (event) => {
  hover = event.pointerType === 'mouse' ? toGrid(event) : null;
  if (stroke && stroke.id === event.pointerId) stroke.to = toGrid(event);
});

for (const type of ['pointerup', 'pointercancel']) {
  canvas.addEventListener(type, (event) => {
    if (stroke && stroke.id === event.pointerId) stroke = null;
  });
}

canvas.addEventListener('pointerleave', () => {
  hover = null;
});

canvas.addEventListener(
  'wheel',
  (event) => {
    event.preventDefault();
    resizeBrush(event.deltaY < 0 ? 1 : -1);
  },
  { passive: false },
);

window.addEventListener('keydown', (event) => {
  if (event.ctrlKey || event.metaKey || event.altKey) return;
  const key = event.key.toLowerCase();
  const match = tools.find((t) => t.key === key);
  if (match) pick(match);
  else if (key === ' ') togglePause();
  else if (key === '.') sandbox.step();
  else if (key === 'c') sandbox.clear();
  else if (key === '[') resizeBrush(-1);
  else if (key === ']') resizeBrush(1);
  else return;
  event.preventDefault();
});

document.getElementById('smaller').addEventListener('click', () => resizeBrush(-1));
document.getElementById('bigger').addEventListener('click', () => resizeBrush(1));
document.getElementById('clear').addEventListener('click', () => sandbox.clear());
document.getElementById('step').addEventListener('click', () => sandbox.step());
pauseButton.addEventListener('click', togglePause);
document.getElementById('share').addEventListener('click', share);
window.addEventListener('hashchange', loadFromLink);
await loadFromLink();

function paint() {
  if (!stroke) return;
  const { from, to } = stroke;
  if (tool.name === 'wind') {
    sandbox.blow(to.x, to.y, brush, (to.x - from.x) * 2, (to.y - from.y) * 2);
  } else {
    sandbox.paint(from.x, from.y, to.x, to.y, brush, elementIds.get(tool.name));
  }
  stroke.from = to;
}

function draw() {
  const pixels = new Uint8ClampedArray(wasm.memory.buffer, sandbox.render(), WIDTH * HEIGHT * 4);
  context.putImageData(new ImageData(pixels, WIDTH, HEIGHT), 0, 0);
  if (hover) {
    context.strokeStyle = 'rgba(230, 223, 196, 0.35)';
    context.beginPath();
    context.arc(hover.x + 0.5, hover.y + 0.5, brush + 0.5, 0, Math.PI * 2);
    context.stroke();
  }
}

let last = performance.now();
let backlog = 0;
let frames = 0;
let lastCount = last;

function frame(now) {
  backlog = Math.min(backlog + now - last, TICK * 4);
  last = now;
  paint();
  while (backlog >= TICK - 1) {
    if (!paused) sandbox.step();
    backlog -= TICK;
  }
  draw();

  frames += 1;
  if (now - lastCount >= 500) {
    fps = Math.round((frames * 1000) / (now - lastCount));
    frames = 0;
    lastCount = now;
    showStatus();
  }
  requestAnimationFrame(frame);
}

requestAnimationFrame(frame);
