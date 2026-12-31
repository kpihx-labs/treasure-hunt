// Original canvas illustrations. Terrain is cached in seeded variations.
export const TILE = 48;
const tiles = new Map();

export function random(seed) {
  return () => {
    seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0;
    return seed / 4294967296;
  };
}

function shape(ctx, fill, points, stroke, width = 1) {
  ctx.beginPath();
  points.forEach(([x, y], i) => i ? ctx.lineTo(x, y) : ctx.moveTo(x, y));
  if (fill) {
    ctx.closePath();
    ctx.fillStyle = fill;
    ctx.fill();
  }
  if (stroke) {
    ctx.strokeStyle = stroke;
    ctx.lineWidth = width;
    ctx.stroke();
  }
}

function oval(ctx, fill, x, y, rx, ry) {
  ctx.fillStyle = fill;
  ctx.beginPath();
  ctx.ellipse(x, y, rx, ry, 0, 0, Math.PI * 2);
  ctx.fill();
}

function gradient(ctx, top, bottom, y = 0, end = 48) {
  const g = ctx.createLinearGradient(0, y, 0, end);
  g.addColorStop(0, top);
  g.addColorStop(1, bottom);
  return g;
}

export function terrain(kind, color, index) {
  const key = `${kind}${color}${index % 12}`;
  if (tiles.has(key)) return tiles.get(key);
  if (tiles.size > 240) tiles.clear();
  const tile = document.createElement('canvas');
  tile.width = tile.height = TILE * 2;
  const g = tile.getContext('2d');
  g.scale(2, 2);
  const r = random(31 * (index % 12) + 3);
  g.fillStyle = color;
  g.fillRect(0, 0, 48, 48);
  if (kind === 'fog' || kind === 'floor') {
    // Brushlike stone facets run through the uncharted part of the cave.
    if (kind === 'fog') {
      g.fillStyle = '#090e18a9';
      g.fillRect(0,0,48,48);
    }
    for (let i=0;i<34;i++) {
      const x=r()*48, y=r()*48, w=2+r()*10, h=1+r()*5;
      shape(g,i%2 ? '#f5cb9420' : '#03060c5a',
        [[x-w,y],[x-1,y-h],[x+w,y-2],[x+w*.48,y+h],[x-w*.72,y+h*.8]]);
      if (i%3 === 0) shape(g,null,[[x-w,y],[x-1,y-h],[x+w,y-2]],'#dae3da20',.6);
    }
    if (kind === 'floor') shape(g,null,[[1,47],[47,47],[47,2]],'#0a10155a');
  } else {
    g.fillStyle = '#150f12';
    g.fillRect(0,0,48,48);
    const top = [[2,6],[7,2],[36,1],[44,5],[46,12],[44,36],[40,43],[10,44],[3,39]];
    shape(g,color,top);
    shape(g,gradient(g,'#f9c67c75','#2b151957',0,43),top,'#191019',1.2);
    shape(g,'#2c1b19',[[3,39],[10,44],[40,43],[44,36],[45,44],[40,47],[9,47],[4,44]]);
    shape(g,null,[[3,36],[4,8],[9,3],[35,2],[43,6]],'#f7ce8c70',1.35);
    const x = 14+r()*18, y = 16+r()*12;
    const seam = [[3,y-9],[9,y-7],[x-3,y],[x,y+5],[x+10,y+3],[45,y+9]];
    shape(g,'#401f242c',[[3,y-9],[9,y-7],[x-3,y],[x,y+5],[x+10,y+3],[45,y+9],[41,42],[10,44],[4,39]]);
    shape(g,null,seam.map(([a,b]) => [a,b+1.6]),'#efbd796b',1.4);
    shape(g,null,seam,'#321c1bd0',1.4);
    shape(g,null,[[x+3,2],[x+1,7],[x+5,12],[x-3,y],[x-9,y+8],[x-13,43]],'#3a2220a9');
    for (let i=0;i<12;i++) {
      const px=5+r()*37, py=4+r()*36, w=1+r()*5, h=1+r()*2;
      shape(g,i%2 ? '#f6ce8e30' : '#2c171b39',
        [[px,py],[px+w,py-h],[px+w*1.5,py],[px+w*.6,py+h]]);
    }
  }
  for (let i=0;i<130;i++) {
    g.fillStyle = i%2 ? '#e7bf8e22' : '#0a090f3c';
    g.fillRect(r()*48,r()*48,.35+r()*1.7,.3+r()*.9);
  }
  tiles.set(key, tile);
  return tile;
}

function masonry(g) {
  g.fillStyle = '#111824';
  g.fillRect(0,0,48,48);
  for (let row=0;row<3;row++) {
    for (let col=-1;col<3;col++) {
      const x=col*22+(row%2)*11, y=row*15+1;
      const stone = [[x+2,y+2],[x+6,y],[x+17,y],[x+21,y+4],[x+19,y+13],[x+3,y+14],[x,y+9]];
      shape(g,gradient(g,'#a4a8aa','#394353',y,y+14),stone,'#242631');
      shape(g,'#d7c5aa3a',[[x+3,y+3],[x+12,y+1],[x+18,y+3],[x+14,y+6],[x+4,y+7]]);
      shape(g,'#20253666',[[x+3,y+9],[x+11,y+10],[x+20,y+7],[x+18,y+13],[x+4,y+13]]);
      shape(g,null,[[x+2,y+8],[x+4,y+3],[x+16,y+1]],'#e3d6c783',.85);
      shape(g,null,[[x+8,y+5],[x+14,y+4],[x+16,y+7]],'#1c243c65',.8);
    }
  }
}

function mummy(g) {
  oval(g,'#0007',24,44,16,3);
  shape(g,'#786450',[[12,21],[33,20],[42,38],[36,45],[8,45],[5,37]]);
  shape(g,'#a3714c',[[10,21],[18,26],[14,45],[5,43],[3,36]]);
  shape(g,'#a3714c',[[33,21],[41,27],[45,39],[37,45],[30,25]]);
  oval(g,gradient(g,'#fce5b5','#9a7954',3,29),24,17,13,14);
  shape(g,'#241e1b',[[11,15],[33,11],[37,16],[32,22],[13,22]]);
  oval(g,'#ffd56d',19,17,2.1,1.3);
  oval(g,'#ffd56d',29,15.8,2.1,1.3);
  for (const seam of [[[15,7],[33,10]], [[12,12],[31,8]], [[13,23],[33,21]], [[17,26],[29,27]], [[16,31],[33,29]], [[16,37],[34,34]], [[14,42],[33,39]]]) {
    shape(g,null,seam,'#ead2a2',2);
  }
  shape(g,'#56827a',[[15,26],[23,31],[33,25],[31,34],[23,39],[16,34]]);
  oval(g,'#f8cb7a',23,34,2,2);
}

function explorer(g, step, [dx,dy]) {
  if (dx<0) { g.translate(48,0); g.scale(-1,1); }
  oval(g,'#0008',24,44,15,3.8);
  shape(g,'#161b1a',[[14,31],[33,31],[34+step,42],[28+step,45],[24,35],[20-step,44],[13-step,44]]);
  shape(g,'#985335',[[15,20],[28,19],[36,26],[34,38],[15,38],[11,28]],'#2b2420');
  shape(g,'#e2a75e',[[13,24],[19,27],[15,36],[10,36],[8,32]]);
  shape(g,'#527871',[[16,24],[31,23],[30,34],[24,37],[17,34]]);
  shape(g,'#dae9c3',[[27,22],[35,22],[31,28],[22,27]]);
  oval(g,'#da9a68',25,17,8,7);
  if (dy<0) {
    shape(g,'#523c30',[[17,15],[31,14],[34,21],[29,24],[19,22]]);
    shape(g,'#56422e',[[15,24],[30,22],[33,31],[26,37],[16,34]],'#d39b61');
    shape(g,null,[[19,26],[28,25],[27,32]],'#ac8056',1.3);
  } else {
    oval(g,'#22231b',28,18,1.2,1.4);
    if (dy>0) oval(g,'#22231b',22,18,1.2,1.4);
  }
  shape(g,gradient(g,'#d7ad72','#66432c',5,17),[[15,15],[17,7],[26,5],[33,9],[34,16],[40,18],[36,20],[10,18],[8,15]],'#36271b');
  shape(g,null,[[16,14],[32,14]],'#fbe5a7',1.8);
  const flame = g.createRadialGradient(36.5,32,1,36.5,32,11);
  flame.addColorStop(0,'#ffb73daa');
  flame.addColorStop(1,'#ffb73d00');
  oval(g,flame,36.5,32,11,11);
  shape(g,null,[[34,28],[35,25],[38,25],[40,29]],'#e8ac62',1.3);
  shape(g,'#c68b4c',[[33,29],[40,29],[41,36],[38,38],[34,37]],'#432c24',1.1);
  shape(g,'#ffeba0',[[35,30],[38,30],[39,35],[35,35]]);
  shape(g,null,[[34,37],[40,37]],'#ffca62',1.3);
}

export function illustration(ctx, id, x, y, size, step = 0, glyph = '?', facing = [1,0]) {
  ctx.save();
  ctx.translate(x,y);
  ctx.scale(size / 48, size / 48);
  ctx.lineJoin = 'round';
  ctx.lineCap = 'round';
  if (!['slab','exit','bonus','player','sentinel','depot'].includes(id)) oval(ctx,'#100d0b75',24,38,15,4);
  switch (id) {
    case 'player': explorer(ctx,step,facing); break;
    case 'slab': masonry(ctx); break;
    case 'sentinel':
    case 'depot': mummy(ctx); break;
    case 'rubble':
      shape(ctx,gradient(ctx,'#a9afa0','#45564d',7,41),[[4,31],[9,17],[16,11],[27,8],[39,16],[44,30],[36,39],[16,41]],'#1a2924',2);
      shape(ctx,'#79867a',[[10,18],[20,15],[26,25],[17,35],[7,31]]);
      shape(ctx,'#a5ad99',[[21,14],[27,11],[36,16],[30,24],[25,24]]);
      shape(ctx,'#516156',[[29,26],[38,19],[42,30],[34,36],[21,38]]);
      shape(ctx,null,[[25,12],[20,21],[24,25],[18,37]],'#35443c',1.8);
      break;
    case 'exit':
    case 'bonus': {
      const gold = id === 'bonus';
      const light = gold ? '#ffe19b' : '#b4e1c4';
      shape(ctx,gradient(ctx,gold ? '#c29a54' : '#909faa','#313442',2,45),
        [[2,44],[3,16],[8,8],[17,2],[31,2],[41,8],[46,16],[46,44]],'#161720',2);
      shape(ctx,gradient(ctx,'#131622',gold ? '#573321' : '#214139',10,44),
        [[8,44],[9,18],[17,10],[31,10],[39,18],[40,44]],'#262332',1.4);
      for (const [x,y] of [[5,34],[5,26],[7,16],[13,8],[24,4],[35,8],[41,16],[43,26],[43,34]]) {
        shape(ctx,null,[[x-2,y],[x+2,y-1]],'#1a202caf',1.5);
      }
      for (let i=0;i<5;i++) {
        const y=20+i*4.5;
        shape(ctx,gradient(ctx,light,gold ? '#91602c' : '#35584b',y,y+4.5),
          [[20-i*2.35,y],[28+i*2.35,y],[30+i*2.35,y+4],[18-i*2.35,y+4]],'#202825',.65);
      }
      shape(ctx,null,[[21,13],[24,16],[27,13]],light,1.5);
      if (gold) {
        shape(ctx,'#fff0c1',[[24,1],[27,5],[24,8],[21,5]],'#774825');
        shape(ctx,null,[[10,45],[38,45]],'#f9ba62',2);
      }
      break;
    }
    case 'gate':
      shape(ctx,'#663f28',[[7,40],[7,15],[14,8],[34,8],[41,15],[41,40]],'#b68c63',2);
      for (let i = 13; i < 40; i+=7) shape(ctx,null,[[i,15],[i,38]],'#221813',2);
      oval(ctx,'#ecc183',30,25,3,4);
      break;
    case 'spikes':
      oval(ctx,'#4d3832',24,34,20,7);
      for (let i = 0; i < 4; i++) {
        const x=6+i*9, y=i%2 ? 40 : 35;
        shape(ctx,gradient(ctx,'#f4b39b','#7a544d',13,39),[[x,y],[x+4,y-22],[x+8,y]],'#422b29');
      }
      break;
    case 'webwalker':
      for (let i=0;i<4;i++) {
        shape(ctx,null,[[20,22+i*3],[11,15+i*4],[4,19+i*6]],'#a4c0c6',2);
        shape(ctx,null,[[28,22+i*3],[37,15+i*4],[44,19+i*6]],'#a4c0c6',2);
      }
      oval(ctx,'#456b79',24,20,10,10);
      oval(ctx,'#7197a0',24,27,8,7);
      oval(ctx,'#f8c892',21,28,2,2); oval(ctx,'#f8c892',27,28,2,2);
      break;
    case 'burrower':
      shape(ctx,null,[[4,37],[18,38],[30,35],[30,30],[14,27],[12,21],[22,19],[33,22]],'#87985e',6);
      oval(ctx,'#b3b97e',34,16,8,7);
      oval(ctx,'#272d20',37,15,1.6,2);
      shape(ctx,null,[[37,21],[43,24],[46,22]],'#e28775',1.5);
      break;
    case 'cache':
      shape(ctx,gradient(ctx,'#a8583a','#472820',22,41),
        [[6,22],[42,20],[40,35],[31,40],[9,37]],'#291a19',1.8);
      shape(ctx,gradient(ctx,'#e1a456','#81442e',12,26),
        [[6,23],[9,16],[16,10],[35,11],[42,17],[43,22],[31,27]],'#613727');
      shape(ctx,null,[[9,20],[16,12],[35,13],[40,17]],'#ffd390',1);
      shape(ctx,null,[[8,28],[30,32],[41,28]],'#f4ab536d');
      shape(ctx,null,[[8,23],[30,28],[42,23]],'#efbb65',1.5);
      shape(ctx,null,[[13,16],[12,24],[14,37]],'#f0cc83',2.2);
      shape(ctx,null,[[33,13],[35,18],[35,25],[34,38]],'#e5b16b',2.2);
      shape(ctx,'#fff0ac',[[21,24],[28,25],[28,32],[21,31]],'#79523c');
      oval(ctx,'#513023',24,28,1,1.5);
      break;
    case 'nugget':
      for (const [x,y,r] of [[12,29,6],[22,31,8],[27,22,8],[35,31,7],[19,22,5]]) {
        shape(ctx,gradient(ctx,'#fff2b0','#b66b2b',y-r,y+r),
          [[x-r,y],[x-r*.5,y-r*.8],[x+r*.45,y-r],[x+r,y-r*.15],[x+r*.56,y+r*.67],[x-r*.6,y+r*.55]],'#774021');
        shape(ctx,null,[[x-r*.62,y],[x-r*.4,y-r*.6],[x+r*.38,y-r*.76]],'#ffec9e',1.1);
      }
      break;
    case 'crystal':
      for (const [a,b,w,h] of [[5,31,14,13],[16,35,18,25],[30,32,14,15]]) {
        shape(ctx,'#5e688f',[[a,b-4],[a+w*.42,b-h],[a+w*.8,b-h*.7],[a+w,b-2],[a+w*.5,b+4]],'#262c43');
        shape(ctx,gradient(ctx,'#bcf0e2','#4a879c',b-h,b+4),[[a,b-4],[a+w*.42,b-h],[a+w*.5,b+4]]);
        shape(ctx,'#e1fff0',[[a+w*.14,b-5],[a+w*.42,b-h+2],[a+w*.38,b-3]]);
      }
      break;
    case 'pick':
      shape(ctx,null,[[12,39],[31,12]],'#8f572b',6);
      shape(ctx,null,[[12,39],[31,12]],'#e0ad6c',2);
      shape(ctx,'#b5cec8',[[15,19],[18,11],[24,8],[31,8],[39,13],[43,23],[31,14],[24,13]],'#3c4c48');
      break;
    case 'charge':
      for (let i=0;i<3;i++) {
        shape(ctx,gradient(ctx,'#ffb288','#a33e34',13,42),[[9+i*7,32-i*2],[18+i*7,13-i*2],[25+i*7,16-i*2],[16+i*7,37-i*2]],'#581f1c');
      }
      shape(ctx,null,[[34,13],[35,7],[41,5]],'#f6d393',2);
      oval(ctx,'#ffef9a',42,5,2.5,2.5);
      break;
    case 'amulet':
      shape(ctx,null,[[24,22],[12,8],[21,4],[32,4],[37,8],[24,22]],'#7e5439',2);
      oval(ctx,'#977140',24,28,12,12);
      oval(ctx,'#edc576',24,28,10,10);
      shape(ctx,'#58877d',[[24,19],[32,28],[24,36],[16,28]],'#37564f');
      shape(ctx,null,[[24,22],[19,28],[24,32]],'#bfe5c6',1.8);
      break;
    case 'shield':
      shape(ctx,gradient(ctx,'#ebc07a','#9f6842',8,41),[[9,11],[24,8],[39,11],[36,28],[24,42],[12,28]],'#60442f',2);
      shape(ctx,'#63887b',[[15,15],[24,12],[33,15],[31,26],[24,35],[17,26]]);
      shape(ctx,'#f9dfa2',[[24,17],[28,23],[24,29],[20,23]]);
      break;
    case 'belt':
      shape(ctx,'#8e5a3f',[[5,17],[43,22],[42,32],[5,26]],'#503927');
      shape(ctx,null,[[18,18],[31,19],[31,29],[18,28],[18,18]],'#edc880',2.5);
      break;
    case 'dart':
      shape(ctx,null,[[9,37],[34,12]],'#e4b979',3);
      shape(ctx,'#cad7c7',[[28,12],[39,7],[34,20],[32,15]],'#526158');
      shape(ctx,'#b86e4e',[[8,36],[6,26],[18,26],[17,37]]);
      break;
    case 'blade':
      shape(ctx,null,[[10,39],[22,27]],'#ac754c',6);
      shape(ctx,gradient(ctx,'#edf4dd','#728e83',7,32),[[19,27],[38,6],[41,14],[34,25],[24,32]],'#46584e');
      shape(ctx,null,[[20,26],[25,32]],'#f6d29a',2);
      break;
    case 'clover':
      shape(ctx,null,[[19,37],[24,24]],'#a9c891',2);
      for (const [a,b] of [[17,19],[24,13],[32,19],[26,27]]) {
        oval(ctx,'#507e60',a,b,7,6);
        oval(ctx,'#8ebc7a',a-1,b-2,4,3);
      }
      break;
    case 'first_aid':
    case 'supply':
      shape(ctx,'#a67b52',[[8,18],[15,11],[36,12],[41,28],[38,38],[10,37]],'#403325',2);
      shape(ctx,'#ead2a2',[[11,18],[37,17],[34,33],[14,34]]);
      if(id === 'first_aid') {
        shape(ctx,null,[[24,20],[24,31]],'#a34d3f',3);
        shape(ctx,null,[[19,25],[29,25]],'#a34d3f',3);
      } else shape(ctx,null,[[19,17],[18,34],[26,33],[28,18]],'#9a5c43',2);
      break;
    case 'survey':
      shape(ctx,'#e2bf86',[[9,13],[35,10],[39,36],[13,39]],'#7d573a',2);
      shape(ctx,null,[[14,18],[23,16],[26,30],[33,28],[33,18]],'#765d45',1.6);
      shape(ctx,null,[[21,24],[29,21],[30,31]],'#b85448',2);
      break;
    case 'flag':
      oval(ctx,'#392420',24,24,13,13);
      oval(ctx,'#aa4e3e',24,23,11,11);
      shape(ctx,null,[[24,16],[24,24]],'#ffe0af',2.6);
      oval(ctx,'#ffe0af',24,29,1.5,1.5);
      break;
    default:
      oval(ctx,'#3d5147',24,23,14,14);
      ctx.font = 'bold 22px system-ui';
      ctx.textAlign = 'center';
      ctx.textBaseline = 'middle';
      ctx.fillStyle = '#ffe6ad';
      ctx.fillText(glyph,24,23,24);
  }
  ctx.restore();
}

export function icon(id, size = 34, glyph) {
  const canvas = document.createElement('canvas');
  canvas.width = canvas.height = size * 2;
  canvas.style.width = canvas.style.height = `${size}px`;
  canvas.setAttribute('aria-hidden', 'true');
  illustration(canvas.getContext('2d'), id, 0, 0, size * 2, 0, glyph);
  return canvas;
}

export function merchant(canvas, id = 'depot') {
  const g = canvas.getContext('2d');
  g.clearRect(0,0,240,240);
  oval(g,'#a97b5977',120,123,88,88);
  oval(g,'#f2d5a5',120,123,82,82);
  g.strokeStyle = '#8f6849';
  g.lineWidth = 2;
  g.beginPath();
  g.arc(120,123,74,0,2*Math.PI);
  g.stroke();
  illustration(g, id, 42, 30, 156);
  illustration(g,'cache',164,134,59);
  illustration(g,'crystal',18,147,55);
}
