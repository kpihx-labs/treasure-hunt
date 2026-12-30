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
  if (kind === 'fog') {
    for (let i = 0; i < 10; i++) oval(g, '#8a938109', r()*48,r()*48, 4+r()*8, 2+r()*4);
  } else if (kind === 'covered') {
    g.fillStyle = gradient(g, '#f3bb6c3e', '#140b06b0');
    g.fillRect(0, 0, 48, 48);
    shape(g, null, [[1,46],[1,1],[46,1]], '#f9ba6b58');
    shape(g, null, [[1,47],[47,47],[47,2]], '#0d0b08', 2);
    const x = 14 + r()*22, y = 13 + r()*22;
    const seam = [[0,y-9],[8,y-7],[x-3,y],[x,y+5],[x+10,y+3],[48,y+9]];
    shape(g, null, seam.map(([a,b]) => [a,b+1.5]), '#f3be7b46', 1.4);
    shape(g, null, seam, '#2b1d13a8', 1.3);
    shape(g, null, [[x+3,0],[x+1,7],[x+5,12],[x-3,y],[x-9,y+8],[x-13,48]], '#2b1d13b0');
    shape(g, '#f3bc7335', [[x+9,y-9],[x+17,y-15],[x+19,y-8],[x+12,y-5]]);
    for (let i = 0; i < 95; i++) {
      g.fillStyle = i % 2 ? '#f5cb8926' : '#1c100939';
      g.fillRect(2+r()*44, 2+r()*44, .6+r()*3, .5+r()*1.3);
    }
  } else {
    g.fillStyle = gradient(g, '#d7e2a610', '#0004');
    g.fillRect(0,0,48,48);
    shape(g, null, [[0,47],[47,47],[47,0]], '#080f1066');
    for (let i = 0; i < 26; i++) {
      const x = r()*48, y = r()*48;
      shape(g, i % 2 ? '#c1cdb314' : '#080e102c', [[x,y],[x+3+r()*5,y-2],[x+4,y+2],[x,y+3]]);
    }
  }
  tiles.set(key, tile);
  return tile;
}

function masonry(g) {
  g.fillStyle = '#172423';
  g.fillRect(0,0,48,48);
  for (let row = 0; row < 3; row++) {
    for (let col = -1; col < 3; col++) {
      const x = col*21 + (row%2)*11, y = row*15+1;
      shape(g, gradient(g,'#81958c','#384941',y,y+14), [[x+2,y+2],[x+6,y],[x+17,y],[x+20,y+4],[x+19,y+13],[x+2,y+13],[x,y+9]],'#212e29');
      shape(g,null,[[x+2,y+9],[x+3,y+3],[x+17,y+2]],'#bac4a987');
      shape(g,null,[[x+8,y+5],[x+14,y+4],[x+16,y+7]],'#1c2a2559');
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

function explorer(g, step) {
  oval(g,'#0008',24,44,15,3.8);
  shape(g,'#161b1a',[[14,31],[33,31],[34+step,42],[28+step,45],[24,35],[20-step,44],[13-step,44]]);
  shape(g,'#985335',[[15,20],[28,19],[36,26],[34,38],[15,38],[11,28]],'#2b2420');
  shape(g,'#e2a75e',[[13,24],[19,27],[15,36],[10,36],[8,32]]);
  shape(g,'#527871',[[16,24],[31,23],[30,34],[24,37],[17,34]]);
  shape(g,'#dae9c3',[[27,22],[35,22],[31,28],[22,27]]);
  oval(g,'#da9a68',25,17,8,7);
  oval(g,'#22231b',28,18,1.2,1.4);
  shape(g,gradient(g,'#d7ad72','#66432c',5,17),[[15,15],[17,7],[26,5],[33,9],[34,16],[40,18],[36,20],[10,18],[8,15]],'#36271b');
  shape(g,null,[[16,14],[32,14]],'#fbe5a7',1.8);
  oval(g,'#3a3527',37,34,4,5);
  oval(g,'#ffe491',37,34,2.6,3.2);
}

export function illustration(ctx, id, x, y, size, step = 0, glyph = '?') {
  ctx.save();
  ctx.translate(x,y);
  ctx.scale(size / 48, size / 48);
  ctx.lineJoin = 'round';
  ctx.lineCap = 'round';
  if (!['slab','exit','bonus','player','sentinel','depot'].includes(id)) oval(ctx,'#100d0b75',24,38,15,4);
  switch (id) {
    case 'player': explorer(ctx,step); break;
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
      const light = id === 'exit' ? '#a7dec4' : '#ffcc75';
      shape(ctx,gradient(ctx,'#8e9b86','#394937',3,44),[[3,44],[3,17],[8,9],[17,3],[32,3],[41,9],[45,17],[45,44]],'#141e18',2);
      shape(ctx,'#162921',[[10,43],[10,18],[18,10],[30,10],[38,18],[38,43]], light, 1.3);
      for (let i = 0; i < 4; i++) {
        const y = 22+i*5;
        shape(ctx,gradient(ctx,light,'#24392d',y,y+5),[[19-i*2,y],[29+i*2,y],[32+i*2,y+4],[16-i*2,y+4]]);
      }
      shape(ctx,null,[[20,15],[24,19],[28,15]],light,2);
      if (id === 'bonus') oval(ctx,light,24,7,3,2);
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
      shape(ctx,'#784327',[[6,24],[9,15],[36,13],[42,22],[40,36],[9,39]],'#2b1c16',2);
      shape(ctx,'#d38b46',[[7,24],[42,21],[39,30],[9,33]],'#e7ba6b');
      shape(ctx,null,[[13,16],[16,36]],'#f0cc83',2);
      shape(ctx,null,[[33,15],[32,35]],'#f0cc83',2);
      oval(ctx,'#fff0ac',24,27,3,4);
      break;
    case 'nugget':
    case 'crystal': {
      const colors = id === 'nugget' ? ['#d28638','#ffdf81','#fff0af'] : ['#587e99','#99d4df','#dcffec'];
      for (const [a,b,w,h] of [[4,31,14,13],[16,35,18,23],[30,32,14,15]]) {
        shape(ctx,colors[0],[[a,b-4],[a+w*.42,b-h],[a+w*.8,b-h*.7],[a+w,b-2],[a+w*.5,b+4]],'#382f25');
        shape(ctx,colors[1],[[a,b-4],[a+w*.42,b-h],[a+w*.5,b+4]]);
        shape(ctx,colors[2],[[a+w*.14,b-5],[a+w*.42,b-h+2],[a+w*.38,b-3]]);
      }
      break;
    }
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
