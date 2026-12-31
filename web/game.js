import { configureControls } from "./controls.js";
import init, { exchange } from './engine.js';
import { terrain, illustration, icon, merchant, random } from './art.js';
import { customizer, humanize } from './custom.js';
import { ambience, cue, soundControl } from './sound.js';

const $ = id => document.getElementById(id);

const shellTheme = $('shell-theme');
function applyShellTheme(theme) {
  const light = theme === 'light';
  document.documentElement.dataset.theme = light ? 'light' : 'dark';
  shellTheme.firstElementChild.textContent = light ? '☀' : '☾';
  shellTheme.setAttribute('aria-label', light ? 'Use dark theme' : 'Use light theme');
}
try { applyShellTheme(localStorage.getItem('treasure-hunt.shell-theme')); } catch {}
shellTheme.onclick = () => {
  const next = document.documentElement.dataset.theme === 'light' ? 'dark' : 'light';
  applyShellTheme(next);
  try { localStorage.setItem('treasure-hunt.shell-theme', next); } catch {}
};
const viewport = $('viewport');
const surface = $('surface');
const canvas = $('board');
const g = canvas.getContext('2d');
let tileSize = 48;
const sprites = new Map();
const fonts = new Map();
const reduced = matchMedia('(prefers-reduced-motion: reduce)');
const catalog = {trap:'traps', obstacle:'obstacles', monster:'monsters', loot:'loot'};
const messages = {
  Disabled:'That rule or tool is disabled.',
  Blocked:'The way is blocked. Try an open route or use a tool.',
  OutOfReach:'Out of reach. Move closer or uncover a route.',
  InvalidTarget:'That action needs a different target.',
  InsufficientCharges:'That tool is out of charges.',
  InsufficientCurrency:'You need more gold.',
  OutOfStock:'This offer is sold out.',
  Finished:'The expedition has ended. Start a new one to play again.',
  FirstRevealRequired:'Explore a tile before using a tool.'
};
const same = (a,b) => a && b && a.x === b.x && a.y === b.y;
const format = new Intl.NumberFormat().format;
const presets = {};
let config, activeSource, view, panel, selected, aim, hover, motion, flagMode = false;
let bursts = [], frame = 0;
let facing = [1,0];
let beltKey = '', shopKey = '', clock = performance.now();

function node(tag,text,className) {
  const item = document.createElement(tag);
  if (text !== undefined) item.textContent = text;
  if (className) item.className = className;
  return item;
}

function request(payload) {
  const reply = JSON.parse(exchange(JSON.stringify(payload)));
  if (reply.error) throw new Error(reply.error);
  return reply;
}

function seedNow() {
  const [a,b] = crypto.getRandomValues(new Uint32Array(2));
  return ((BigInt(a) << 32n) | BigInt(b)).toString();
}

function configure(text,seed,replay) {
  const next = JSON.parse(text);
  const reply = request({command:'configure',config:text,seed,replay});
  ++routeId;
  config = next;
  activeSource = text;
  clock = performance.now();
  selected = aim = hover = motion = null;
  bursts = [];
  sync(reply.view, true);
}

function play(action, quiet = false) {
  try {
    const {view:next,events} = request({command:'play',action});
    const old = view;
    const transition = old.level !== next.level || Boolean(old.shop) !== Boolean(next.shop)
      || events.some(e => e.kind === 'entered' || e.kind === 'returned');
    const moved = next.board && old.board && !same(next.board.adventurer,old.board.adventurer);
    const now = performance.now();
    if (moved && !transition) {
      facing = [next.board.adventurer.x-old.board.adventurer.x,
        next.board.adventurer.y-old.board.adventurer.y];
      motion = {from:old.board.adventurer,to:next.board.adventurer,start:now};
      aim = next.board.adventurer;
    }
    const notes = [];
    let effect = moved ? 'step' : null;
    for (const event of events) {
      const {kind,at} = event;
      if (kind === 'tool_used') {
        const tool = config.tools[event.tool];
        effect = tool.visual === 'charge' ? 'blast' : tool.visual === 'survey' ? 'map' : 'dig';
        burst(at,effect,now);
        notes.push(`${tool.label} used.`);
      } else if (kind === 'collected') {
        burst(at,'loot',now);
        effect = 'loot';
        notes.push(`Collected ${config.loot[event.loot].label}.`);
      } else if (kind === 'trap_triggered' || kind === 'monster_attacked') {
        burst(at,'danger',now);
        effect = 'danger';
        notes.push(`${kind === 'trap_triggered' ? config.traps[event.trap].label : config.monsters[event.monster].label} struck.`);
      } else if (kind === 'damaged') notes.push(`Lost ${event.amount} heart${event.amount === 1 ? '' : 's'}.`);
      else if (kind === 'shield_absorbed') notes.push('Shield absorbed the hit.');
      else if (kind === 'reborn') notes.push('The amulet restored your hearts.');
      else if (kind === 'bought') {
        notes.push(`Paid ${format(event.price)} gold.`);
        effect = 'loot';
      } else if (kind === 'finished') {
        notes.push(event.status === 'won' ? 'Expedition complete.' : 'Expedition lost.');
        effect = 'transition';
      }
    }
    if (action.action === 'flag') notes.push(next.board.cells[index(action.at,next.board)].flagged ? 'Danger marked.' : 'Marker removed.');
    if (transition) {
      effect = 'transition';
      if (next.shop) notes.push('Trading post reached.');
      else notes.push(`Entered ${config.progression.levels[next.level].label}.`);
    }
    if (effect) cue(effect,config.themes[next.theme].audio);
    sync(next,transition,quiet && !transition && !events.length);
    if (notes.length) announce(notes.join(' '));
    else if (!quiet) announce(moved ? describe(next.board.adventurer) : defaultNotice());
    return true;
  } catch (error) {
    if (!quiet) announce(messages[error.message] ?? error.message);
    return false;
  }
}

function announce(text) {
  $(view?.shop ? 'shop-notice' : 'notice').textContent = text;
}

function defaultNotice() {
  if (view?.status === 'won') return 'Expedition complete.';
  if (view?.status === 'lost') return 'Expedition lost.';
  if (view?.board?.awaiting_first_reveal) return 'Choose a tile to begin.';
  return config.rules.adventurer_movement_required
    ? 'Select a tile to explore. Right-click or use Flag mode to mark danger.'
    : 'Select a tile to reveal it. Mark suspected traps with Flag mode.';
}

function stats() {
  const items = [];
  const add = (name,value,style) => {
    const row = node('div',undefined,'stat');
    row.append(node('span',name),node('strong',value,style));
    items.push(row);
  };
  if (view.hearts !== null) {
    const hearts = view.max_hearts <= 8
      ? '♥'.repeat(view.hearts) + '♡'.repeat(view.max_hearts - view.hearts) : `${view.hearts} / ${view.max_hearts}`;
    add('Hearts',hearts,'hearts');
    items.at(-1).lastChild.setAttribute('aria-label',`${view.hearts} of ${view.max_hearts} hearts`);
  }
  add('Gold',format(view.currency),'gold');
  if (view.shields) add('Shields',format(view.shields));
  if (view.rebirth) add('Rebirth',format(view.rebirth));
  add('Fields cleared',format(view.fields_completed));
  const ms = view.remaining_ms ?? view.elapsed_ms;
  if (ms !== null) {
    const seconds = view.remaining_ms !== null ? Math.ceil(ms/1000) : Math.floor(ms/1000);
    add(view.remaining_ms !== null ? 'Time left' : 'Elapsed',
      `${Math.floor(seconds/60)}:${String(seconds%60).padStart(2,'0')}`);
  }
  $('stats').replaceChildren(...items);
}

function glyph(id) {
  const theme = config.themes[view.theme];
  return (theme.visuals[id] ?? theme.tiles.fallback).glyph;
}

function toolKeys() { return Object.keys(view.tools); }

function renderBelt() {
  const key = JSON.stringify([view.tools, selected, view.theme]);
  if (beltKey === key) return;
  beltKey = key;
  const previous = document.activeElement?.dataset.tool;
  $('tools').replaceChildren();
  toolKeys().forEach((id,i) => {
    const definition = config.tools[id];
    const stock = view.tools[id];
    const button = node('button',undefined,'tool');
    button.dataset.tool = id;
    button.setAttribute('aria-pressed',String(selected === id));
    button.disabled = !config.rules.infinite_tools &&
      (!stock.charges || stock.charges < definition.charges_per_use);
    button.title = `${definition.label} · range ${definition.range} · radius ${definition.radius}`;
    button.append(icon(definition.visual,30,glyph(definition.visual)),node('span',definition.label,'tool-label'),
      node('small',config.rules.infinite_tools ? '∞' : `${stock.charges}/${stock.capacity}`));
    if (i < 9) button.append(node('kbd',i+1));
    button.onclick = () => selectTool(id);
    $('tools').append(button);
    if (previous === id && !button.disabled) button.focus({preventScroll:true});
  });
  if (previous && !document.querySelector(`[data-tool="${CSS.escape(previous)}"]:not(:disabled)`)) viewport.focus({preventScroll:true});
  if (!toolKeys().length) $('tools').append(node('p','No tools available.','eyebrow'));
}

function selectTool(id) {
  const tool = config.tools[id], stock = view.tools[id];
  if (!view.board || view.shop || !stock) return;
  if (!config.rules.infinite_tools && (!stock.charges || stock.charges < tool.charges_per_use)) {
    announce(messages.InsufficientCharges);
    return;
  }
  viewport.focus({preventScroll:true});
  hover = null;
  if (tool.target === 'self') {
    play({action:'use_tool',tool:id,at:null});
    return;
  }
  selected = selected === id ? null : id;
  setFlag(false);
  renderBelt();
  announce(selected ? `Aim ${tool.label}. Select a tile or use Shift + arrows and Enter.` : defaultNotice());
  schedule();
}

function renderShop() {
  const dialog = $('shop');
  if (!view.shop) {
    if (dialog.open) dialog.close();
    shopKey = '';
    return;
  }
  const shop = config.shops[view.shop];
  const key = JSON.stringify([view.shop,view.currency,view.offers,shop.visual]);
  if (key !== shopKey) {
    shopKey = key;
    $('shop-title').textContent = shop.label;
    $('balance').textContent = `${format(view.currency)} gold available`;
    merchant($('merchant'),shop.visual);
    const previous = document.activeElement?.dataset.offer;
    $('offers').replaceChildren();
    for (const offer of view.offers) {
      const effect = offer.effects[0];
      const effectIcons = {grant_rebirth:'amulet', grant_shield:'shield', increase_tool_capacity:'belt'};
      const id = effectIcons[effect?.kind] ?? config.tools[effect?.tool]?.visual ?? 'cache';
      const card = node('article',undefined,'offer');
      const button = node('button',offer.remaining === 0 ? 'Sold out' : `Buy · ${format(offer.price)} gold`);
      button.dataset.offer = offer.id;
      button.disabled = offer.remaining === 0 || view.currency < offer.price;
      button.onclick = () => play({action:'buy',offer:offer.id});
      const descriptions = offer.effects.map(e => {
        const tool = config.tools[e.tool]?.label;
        return [humanize(e.kind),e.amount,tool].filter(value => value !== undefined).join(' · ');
      });
      card.append(icon(id,44,glyph(id)),node('strong',offer.label),
        node('p',descriptions.join(' / ')),
        node('p',offer.remaining === null ? 'Unlimited stock' : `${offer.remaining} in stock`),button);
      $('offers').append(card);
      if (previous === offer.id) (button.disabled ? $('leave') : button).focus();
    }
  }
  if (!dialog.open) {
    $('shop-notice').textContent = '';
    dialog.showModal();
  }
}

function sizeBoard(board) {
  const size = config.themes[view.theme].tile_size;
  tileSize = board.full_reveal
    ? Math.max(1, Math.min(size, Math.floor(viewport.clientWidth / board.width),
      Math.floor(viewport.clientHeight / board.height)))
    : size;
  surface.style.width = `${board.width * tileSize}px`;
  surface.style.height = `${board.height * tileSize}px`;
}

function sync(next, reset = false, timerOnly = false) {
  view = next;
  ambience(config.themes[view.theme].audio.ambient);
  stats();
  if (timerOnly) return;
  $('preset-label').textContent = config.label;
  $('level').textContent = config.progression.levels[view.level].label;
  $('seed-label').textContent = `Seed ${view.scope.seed}`;
  if (reset) {
    motion = hover = selected = null;
    facing = [1,0];
    aim = view.board?.adventurer;
    beltKey = shopKey = '';
    announce(defaultNotice());
  }
  $('stage').textContent = view.status !== 'playing' ? humanize(view.status)
    : view.shop ? 'Trading post' : config.progression.levels[view.level].kind === 'bonus'
      ? 'Bonus passage' : `Floor ${view.fields_completed + 1}`;
  const board = view.board;
  const mode = board?.full_reveal ? ' · Full map'
    : board?.full_reveal_limited ? ' · Full map exceeds cell limit' : '';
  $('board-size').textContent = board ? `${board.width} × ${board.height}${mode}` : '';
  if (view.board) {
    sizeBoard(view.board);
    if (reset) {
      viewport.scrollLeft = Math.max(0, aim.x*tileSize - viewport.clientWidth/2);
      viewport.scrollTop = Math.max(0, aim.y*tileSize - viewport.clientHeight/2);
    } else if (motion) follow(view.board.adventurer);
    viewport.setAttribute('aria-label',`Excavation map. ${describe(aim ?? view.board.adventurer)}`);
  } else {
    surface.style.width = surface.style.height = '';
  }
  $('flag').disabled = config.tuning.flags_enabled !== true;
  if ($('flag').disabled) setFlag(false);
  renderBelt();
  renderShop();
  schedule();
}

function index(point,board = view.board) { return point.y*board.width+point.x; }
function cell(point) { return view.board.cells[index(point)]; }
function inBounds(point) {
  const board = view?.board;
  return board && point && point.x >= 0 && point.y >= 0 && point.x < board.width && point.y < board.height;
}

function describe(point) {
  if (!inBounds(point)) return '';
  const c = cell(point), f = c.feature;
  const detail = !c.visible ? 'Unseen' : c.flagged ? 'Marked danger'
    : f?.kind === 'stair' ? (f.stair === 'bonus' ? 'Bonus stairs' : 'Exit stairs')
    : f ? config[catalog[f.kind]][f.id].label
    : (c.revealed || (view.board.full_reveal && !view.board.awaiting_first_reveal)) ? (c.clue ? `Clue ${c.clue}` : 'Open floor') : 'Covered ground';
  return `${detail} · column ${point.x+1}, row ${point.y+1}`;
}

function follow(point) {
  const x = point.x*tileSize, y = point.y*tileSize;
  const margin = tileSize*1.5;
  if (x < viewport.scrollLeft+margin) viewport.scrollLeft = x-margin;
  else if (x+tileSize > viewport.scrollLeft+viewport.clientWidth-margin) viewport.scrollLeft = x+tileSize-viewport.clientWidth+margin;
  if (y < viewport.scrollTop+margin) viewport.scrollTop = y-margin;
  else if (y+tileSize > viewport.scrollTop+viewport.clientHeight-margin) viewport.scrollTop = y+tileSize-viewport.clientHeight+margin;
}

const directions = [[0,-1],[1,0],[0,1],[-1,0]];
function route(goal, preview = false) {
  const board = view.board, start = board.adventurer;
  if (same(goal,start)) return [goal];
  const deltas = config.tuning.move_neighbors === 8
    ? [...directions,[1,1],[1,-1],[-1,1],[-1,-1]] : directions;
  const queue = [start];
  const parents = new Map([[index(start),null]]);
  for (let i=0;i<queue.length;i++) {
    const point = queue[i];
    for (const [dx,dy] of deltas) {
      const next = {x:point.x+dx,y:point.y+dy};
      if (!inBounds(next) || parents.has(index(next))) continue;
      const c = cell(next), f = c.feature;
      if ((!same(next,goal) || preview) && ((c.flagged && !config.tuning.allow_move_on_flags) ||
          ((f?.kind === 'obstacle' || f?.kind === 'monster') &&
            config[catalog[f.kind]][f.id].blocks_movement))) continue;
      if (same(next,goal)) {
        const path = [goal];
        for (let p = point; !same(p,start); p = parents.get(index(p))) path.push(p);
        return path.reverse();
      }
      if (!c.revealed || c.flagged || ['trap','monster','stair'].includes(f?.kind)) continue;
      parents.set(index(next),point);
      queue.push(next);
    }
  }
  return [];
}

let routeId = 0;
async function travel(at) {
  const path = config.rules.adventurer_movement_required ? route(at) : [at];
  if (!path.length) { announce(messages.OutOfReach); return; }
  const token = ++routeId;
  const level = view.level;
  for (const point of path) {
    if (token !== routeId || view.level !== level || view.shop || view.status !== 'playing') break;
    if (!play({action:'explore',at:point}) || !same(view.board?.adventurer,point)) break;
    if (!same(point,at)) await new Promise(resolve => setTimeout(resolve,125));
  }
}

function activate(at) {
  if (!inBounds(at) || view.shop) return;
  ++routeId;
  aim = at;
  if (flagMode) play({action:'flag',at});
  else if (selected) {
    const tool = selected;
    if (play({action:'use_tool',tool,at})) {
      selected = null;
      renderBelt();
    }
  } else void travel(at);
  schedule();
}

function setFlag(enabled) {
  flagMode = enabled && !$('flag').disabled;
  $('flag').setAttribute('aria-pressed',String(flagMode));
  if (flagMode) {
    selected = null;
    renderBelt();
  }
}

function fromPointer(event) {
  const rect = surface.getBoundingClientRect();
  return {x:Math.floor((event.clientX-rect.left)/tileSize),y:Math.floor((event.clientY-rect.top)/tileSize)};
}

canvas.onclick = event => {
  viewport.focus({preventScroll:true});
  activate(fromPointer(event));
};
canvas.onauxclick = event => {
  const at = fromPointer(event);
  if (event.button !== 1 || !inBounds(at) || view.shop) return;
  event.preventDefault();
  ++routeId;
  aim = at;
  play({action:'chord',at});
};
canvas.onmousedown = event => { if (event.button === 1) event.preventDefault(); };
canvas.oncontextmenu = event => {
  event.preventDefault();
  const at = fromPointer(event);
  if (!inBounds(at) || view.shop) return;
  ++routeId;
  aim = at;
  play({action:'flag',at});
};
canvas.onpointermove = event => {
  const at = fromPointer(event);
  hover = event.pointerType !== 'touch' && inBounds(at) ? at : null;
  schedule();
};
canvas.onpointerleave = () => { hover = null; schedule(); };

const directionNames = ['up', 'right', 'down', 'left'];
function dispatchControl(action, shift = false, repeat = false) {
  if (!action || !view?.board || document.querySelector('dialog[open]')) return;
  const delta = directions[directionNames.indexOf(action)];
  if (delta) {
    ++routeId;
    const targeting = shift || selected || !config.rules.adventurer_movement_required;
    const origin = targeting ? aim ?? view.board.adventurer : view.board.adventurer;
    const at = {x:origin.x+delta[0],y:origin.y+delta[1]};
    if (!inBounds(at)) return;
    hover = null;
    if (targeting) {
      aim = at;
      follow(at);
      const description = describe(at);
      viewport.setAttribute('aria-label',`Excavation map. ${description}`);
      announce(description);
      schedule();
    } else play({action:'explore',at});
    return;
  }
  if (repeat) return;
  if (/^tool_[1-9]$/.test(action)) selectTool(toolKeys()[Number(action.at(-1))-1]);
  else if (action === 'activate') activate(aim ?? view.board.adventurer);
  else if (action === 'flag') { ++routeId; play({action:'flag',at:aim ?? view.board.adventurer}); }
  else if (action === 'chord') { ++routeId; play({action:'chord',at:aim ?? view.board.adventurer}); }
  else if (action === 'cancel') {
    ++routeId;
    selected = hover = null;
    setFlag(false);
    renderBelt();
    announce(defaultNotice());
    schedule();
  }
}

const controlAction = configureControls({
  launcher: $('input-settings'), touch: $('touch-controls'), dispatch: dispatchControl,
  defaults: {
    up: ['ArrowUp', 'w'], right: ['ArrowRight', 'd'], down: ['ArrowDown', 's'], left: ['ArrowLeft', 'a'],
    activate: ['Enter', ' '], flag: ['f'], chord: ['c'], cancel: ['Escape'],
    ...Object.fromEntries(Array.from({length: 9}, (_, i) => [`tool_${i+1}`, [String(i+1)]])),
  },
});
document.addEventListener('keydown', event => {
  if (event.target !== document.body && event.target !== viewport) return;
  const action = controlAction(event);
  if (!action) return;
  event.preventDefault();
  dispatchControl(action, event.shiftKey, event.repeat);
});

function burst(at,kind,start) {
  if (reduced.matches) return;
  const r = random((start*100) | 0);
  const color = {blast:'#f9a957',dig:'#cf9c64',map:'#adf4da',loot:'#ffdf80',danger:'#ff8879'}[kind];
  const phases = {danger:'damage',loot:'loot'};
  const duration = config.themes[view.theme].animation_ms[phases[kind] ?? 'reveal'];
  if (!duration) return;
  const count = kind === 'blast' ? 45 : 17;
  for (let i=0;i<count;i++) {
    const angle = r()*Math.PI*2;
    const speed = (.03+r()*.13)*(kind === 'blast' ? 1.8 : 1);
    bursts.push({x:(at.x+.5)*tileSize,y:(at.y+.5)*tileSize,start,life:duration*(2.5+r()*1.8),
      vx:Math.cos(angle)*speed,vy:Math.sin(angle)*speed-.035,size:1.5+r()*4,color});
  }
}

function clueFont(path) {
  if (!path) return 'system-ui';
  if (!fonts.has(path)) {
    const family = `CavernClue${fonts.size}`;
    const face = new FontFace(family,`url("${new URL(path,location.href)}")`);
    fonts.set(path,face);
    face.load().then(() => { document.fonts.add(face); schedule(); }).catch(() => {});
  }
  const face = fonts.get(path);
  return face.status === 'loaded' ? face.family : 'system-ui';
}

function drawSprite(path, x, y) {
  if (!path) return false;
  if (!sprites.has(path)) {
    const image = new Image();
    image.onload = schedule;
    image.src = new URL(path,location.href);
    sprites.set(path,image);
  }
  const image = sprites.get(path);
  if (!image.complete || !image.naturalWidth) return false;
  g.drawImage(image,x,y,tileSize,tileSize);
  return true;
}

function schedule() {
  if (!frame) frame = requestAnimationFrame(paint);
}

function targetInReach(at, tool) {
  const {board} = view, c = cell(at), f = c.feature;
  const dx = Math.abs(at.x-board.adventurer.x), dy = Math.abs(at.y-board.adventurer.y);
  if (board.awaiting_first_reveal || !c.visible ||
      (config.rules.adventurer_movement_required && Math.max(dx,dy) > tool.range)) return false;
  if (tool.target === 'monster' && f?.kind !== 'monster') return false;
  if (tool.target === 'obstacle' && f?.kind !== 'obstacle') return false;
  return !f || f.kind === 'stair' ||
    tool.required_tags.every(tag => config[catalog[f.kind]][f.id].tags.includes(tag));
}

function lightCavern(x, y, radius, width, height) {
  const shadow = g.createRadialGradient(x,y,0,x,y,radius);
  shadow.addColorStop(0,'#090d1600');
  shadow.addColorStop(.33,'#090d160c');
  shadow.addColorStop(.62,'#090d1669');
  shadow.addColorStop(.84,'#090d16cb');
  shadow.addColorStop(1,'#090d16f3');
  g.fillStyle = shadow;
  g.fillRect(0,0,width,height);

  const glow = g.createRadialGradient(x,y,0,x,y,radius*.84);
  glow.addColorStop(0,'#ffb24c59');
  glow.addColorStop(.32,'#f3a64b37');
  glow.addColorStop(.70,'#e28b3020');
  glow.addColorStop(1,'#e28b3000');
  g.globalCompositeOperation = 'screen';
  g.fillStyle = glow;
  g.fillRect(0,0,width,height);
  g.globalCompositeOperation = 'source-over';
}

function drawTarget(px, py, color, dig) {
  const edge = tileSize-5;
  g.lineWidth = 1.5;
  g.fillStyle = color+'24';
  g.fillRect(px+3,py+3,edge-1,edge-1);
  g.strokeStyle = color;
  g.beginPath();
  g.roundRect(px+2.5,py+2.5,edge,edge,5);
  g.stroke();
  if (dig) {
    g.beginPath();
    g.moveTo(px+tileSize*.39,py+8);
    g.lineTo(px+tileSize*.50,py+13);
    g.lineTo(px+tileSize*.61,py+8);
    g.stroke();
  }
}

function paint(now) {
  frame = 0;
  const topLeft = {x:viewport.scrollLeft,y:viewport.scrollTop};
  const board = view?.board;
  const width = board ? Math.min(viewport.clientWidth,board.width*tileSize-topLeft.x) : viewport.clientWidth;
  const height = board ? Math.min(viewport.clientHeight,board.height*tileSize-topLeft.y) : viewport.clientHeight;
  const scale = Math.min(2,devicePixelRatio || 1);
  canvas.style.left = `${topLeft.x}px`;
  canvas.style.top = `${topLeft.y}px`;
  canvas.style.width = `${width}px`;
  canvas.style.height = `${height}px`;
  if (canvas.width !== Math.round(width*scale)) canvas.width = Math.round(width*scale);
  if (canvas.height !== Math.round(height*scale)) canvas.height = Math.round(height*scale);
  g.setTransform(scale,0,0,scale,0,0);
  g.clearRect(0,0,width,height);
  if (!board) return;
  const theme = config.themes[view.theme];
  const adventure = config.rules.adventurer_movement_required;
  const usingLamp = board.lantern_lit;
  const focus = hover ?? aim;
  const tool = config.tools[selected];
  const active = view.status === 'playing' && !view.shop;
  const toolReach = active && tool && inBounds(focus) && targetInReach(focus,tool);
  const path = active && !tool && !flagMode && adventure && inBounds(focus) &&
    cell(focus).visible && !same(focus,board.adventurer) ? route(focus,true) : [];
  const duration = theme.animation_ms.move;
  const progress = motion && duration && !reduced.matches ? Math.min(1,(now-motion.start)/duration) : 1;
  const where = progress < 1 ? {
    x:motion.from.x+(motion.to.x-motion.from.x)*progress,
    y:motion.from.y+(motion.to.y-motion.from.y)*progress
  } : board.adventurer;
  const px = where.x*tileSize-topLeft.x, py = where.y*tileSize-topLeft.y;
  const bob = progress<1 ? Math.sin(progress*Math.PI)*tileSize*.075 : 0;
  const lampX = px+tileSize*(facing[0]<0 ? .24 : .76);
  const lampY = py+tileSize*.67-bob;

  g.save();
  g.beginPath();
  g.rect(-topLeft.x,-topLeft.y,board.width*tileSize,board.height*tileSize);
  g.clip();
  const tiles = [];
  for (let y=Math.floor(topLeft.y/tileSize);y<Math.min(board.height,Math.ceil((topLeft.y+height)/tileSize));y++) {
    for (let x=Math.floor(topLeft.x/tileSize);x<Math.min(board.width,Math.ceil((topLeft.x+width)/tileSize));x++) {
      const point = {x,y}, i = index(point), c = board.cells[i];
      const tx = x*tileSize-topLeft.x, ty = y*tileSize-topLeft.y;
      const kind = !c.visible ? 'fog'
        : (c.revealed || (board.full_reveal && !board.awaiting_first_reveal)) ? 'floor' : 'covered';
      if (!drawSprite(theme.tiles[kind]?.sprite,tx,ty)) {
        g.drawImage(terrain(kind,theme.tiles[kind]?.background ?? theme.palette.canvas,i),tx,ty,tileSize,tileSize);
      }
      const f = c.feature;
      if (f) {
        const id = f.kind === 'stair' ? f.stair : config[catalog[f.kind]][f.id].visual;
        g.globalAlpha = f.spent ? .73 : 1;
        const visual = f.kind === 'stair' ? theme.tiles[f.stair === 'bonus' ? 'bonus_exit' : 'exit'] : theme.visuals[id];
        if (!drawSprite(visual?.sprite,tx,ty)) illustration(g,id,tx,ty,tileSize,0,glyph(id));
        g.globalAlpha = 1;
      }
      tiles.push({point,c,tx,ty});
    }
  }
  if (usingLamp) lightCavern(lampX,lampY,(config.tuning.sight_radius+.6)*tileSize,width,height);

  for (const {point,c,tx,ty} of tiles) {
    if (c.clue && !same(point,board.adventurer)) {
      g.font = `bold ${tileSize*.44}px ${clueFont(theme.font)}`;
      g.textAlign = 'center';
      g.textBaseline = 'middle';
      g.lineWidth = 3.5;
      g.strokeStyle = '#141318';
      g.fillStyle = theme.palette.reward;
      g.strokeText(c.clue,tx+tileSize/2,ty+tileSize/2);
      g.fillText(c.clue,tx+tileSize/2,ty+tileSize/2);
    }
    if (c.flagged && !drawSprite(theme.tiles.flag.sprite,tx,ty)) illustration(g,'flag',tx,ty,tileSize);
    if (toolReach && c.visible) {
      const dx = Math.abs(point.x-focus.x), dy = Math.abs(point.y-focus.y);
      if ((tool.area === 'diamond' ? dx+dy : Math.max(dx,dy)) <= tool.radius) {
        g.fillStyle = theme.palette.reward+'38';
        g.fillRect(tx+2,ty+2,tileSize-4,tileSize-4);
      }
    }
  }
  if (path.length > 1) {
    g.strokeStyle = theme.palette.accent+'b0';
    g.lineWidth = 2;
    g.setLineDash([2,5]);
    g.beginPath();
    g.moveTo(px+tileSize/2,py+tileSize/2);
    for (const p of path) g.lineTo((p.x+.5)*tileSize-topLeft.x,(p.y+.5)*tileSize-topLeft.y);
    g.stroke();
    g.setLineDash([]);
  }
  if (active && inBounds(focus) && (!same(focus,board.adventurer) || tool || !adventure)) {
    const reachable = tool ? toolReach : flagMode ? cell(focus).visible && !cell(focus).revealed
      : !adventure || path.length > 0;
    drawTarget(focus.x*tileSize-topLeft.x,focus.y*tileSize-topLeft.y,
      reachable ? (tool ? theme.palette.reward : theme.palette.accent) : theme.palette.danger,
      reachable && !tool && !flagMode && !cell(focus).revealed);
  }
  if (adventure || !board.awaiting_first_reveal) {
    if (adventure) {
      const [dx,dy] = facing;
      g.save();
      g.translate(px+tileSize/2,py+tileSize/2);
      g.rotate(Math.atan2(dy,dx));
      g.fillStyle = theme.palette.accent;
      g.beginPath();
      g.moveTo(tileSize*.47,0);
      g.lineTo(tileSize*.35,-tileSize*.10);
      g.lineTo(tileSize*.35,tileSize*.10);
      g.fill();
      g.restore();
    }
    if (!drawSprite(theme.tiles.player.sprite,px,py-bob)) {
      illustration(g,'player',px,py-bob,tileSize,progress<1 ? Math.sin(progress*Math.PI*2)*4 : 0,'@',facing);
    }
  }
  g.restore();
  bursts = bursts.filter(p => now-p.start < p.life);
  for (const p of bursts) {
    const t = now-p.start;
    g.globalAlpha = Math.max(0,1-t/p.life);
    g.fillStyle = p.color;
    g.fillRect(p.x+p.vx*t-topLeft.x,p.y+p.vy*t+.00019*t*t-topLeft.y,p.size,p.size);
  }
  g.globalAlpha = 1;
  if (progress < 1 || bursts.length) schedule();
}

async function boot() {
  const ids = ['adventure-classic','minesweeper-pure','hardcore-abyss','sandbox-custom'];
  await Promise.all([init(),...ids.map(async id => {
    const response = await fetch(`config/presets/${id}.json`);
    if (!response.ok) throw new Error(`Could not load ${id}.`);
    return [id,await response.text()];
  })]).then(([, ...entries]) => Object.assign(presets,Object.fromEntries(entries)));
  panel = customizer(presets,configure,() => { ++routeId; clock = performance.now(); });
  const query = new URLSearchParams(location.search);
  const id = Object.hasOwn(presets,query.get('preset')) ? query.get('preset') : 'adventure-classic';
  const configText = presets[id];
  const seed = query.get('seed') ?? JSON.parse(configText).tuning.default_seed ?? seedNow();
  panel.replace(configText,seed,id);
  try { configure(configText,String(seed),false); }
  catch (error) { announce(error.message); }
}

$('restart').onclick = () => {
  if (!config) return;
  const seed = String(config.tuning.default_seed ?? seedNow());
  const preset = Object.keys(presets).find(id => presets[id] === activeSource) ?? '';
  try {
    configure(activeSource,seed,false);
    panel.replace(activeSource,seed,preset);
    viewport.focus({preventScroll:true});
  } catch (error) { announce(error.message); }
};
$('flag').onclick = () => {
  if (!view?.board) return;
  ++routeId;
  setFlag(!flagMode);
  viewport.focus({preventScroll:true});
  announce(flagMode ? 'Flag mode. Select covered tiles to mark or unmark them.' : defaultNotice());
  schedule();
};
$('shop').addEventListener('cancel',event => event.preventDefault());
$('leave').onclick = () => {
  if (play({action:'leave_shop'})) viewport.focus({preventScroll:true});
};
$('custom').addEventListener('close',() => {
  clock = performance.now();
  if (view?.shop && !$('shop').open) renderShop();
});
viewport.addEventListener('scroll',schedule,{passive:true});
new ResizeObserver(() => {
  if (view?.board) sizeBoard(view.board);
  schedule();
}).observe(viewport);
document.addEventListener('visibilitychange',() => { clock = performance.now(); });
soundControl($('sound'));
setInterval(() => {
  const now = performance.now(), milliseconds = Math.floor(now-clock);
  clock = now;
  if (!document.hidden && view?.status === 'playing' && !view.shop && !$('custom').open && view.elapsed_ms !== null) {
    play({action:'advance_time',milliseconds},true);
  }
}, 1000);

boot().catch(error => announce(`Could not start the browser engine. ${error.message}`));
