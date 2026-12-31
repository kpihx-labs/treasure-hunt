/* Run against the static build with Playwright and its Chromium installed. */
const assert = require('node:assert/strict');
const fs = require('node:fs/promises');
const path = require('node:path');
const { chromium, devices } = require(process.env.PLAYWRIGHT_MODULE || 'playwright');

const root = path.join(__dirname, '..');
const proofDir = process.env.PROOF_DIR || path.join(root, 'work', 'proofs');
const url = process.env.PROOF_URL || 'http://127.0.0.1:8000/';
const base = new URL('?seed=42', url).href;
const fixtureSeed = '18446744073709551614';
const place = (x,y,catalog,entity) => ({at:{x,y},catalog,entity});
const wall = (x,y) => place(x,y,'obstacles','slab');
const trap = (x,y) => place(x,y,'traps','spikes');
const zeroSpawns = () => ({traps:{},obstacles:{},monsters:{},loot:{}});

function scenario(config) {
  config.id = 'visual-proof';
  config.label = 'Proof expedition';
  config.tuning.sight_radius = 6;
  config.rules.bonus_levels_enabled = false;
  config.monsters.webwalker.behavior = 'stationary';
  config.monsters.sentinel.behavior = 'stationary';
  const levels = config.progression.levels;
  delete levels.salt_pocket;
  levels.foothills.transitions = {complete:'cistern'};
  levels.foothills.spawns = zeroSpawns();
  levels.foothills.board = {
    width:20,height:11,seed:null,start:{x:1,y:5},exit:{x:18,y:5},
    placements:[
      place(3,5,'obstacles','rubble'),place(4,4,'obstacles','rubble'),
      place(5,5,'loot','cache'),place(8,5,'loot','crystal'),place(10,4,'loot','nugget'),
      place(10,6,'monsters','webwalker'),place(12,4,'monsters','burrower'),
      place(15,6,'monsters','sentinel'),
      trap(3,6),trap(4,6),trap(5,4),trap(7,5),trap(9,3),trap(11,7),trap(14,3),
      ...[1,2,3,7,8,9,10,14,15,16,17].map(x => wall(x,2)),
      ...[2,3,4,5,8,9,10,13,14,15,16].map(x => wall(x,8)),
      wall(11,3),wall(11,4),wall(12,8),wall(16,7),wall(16,6)
    ]
  };
  levels.cistern.spawns = zeroSpawns();
  levels.cistern.board = {
    width:18,height:10,seed:null,start:{x:1,y:4},exit:{x:16,y:4},
    placements:[
      trap(4,3),trap(8,5),trap(11,3),trap(14,6),
      place(5,4,'loot','nugget'),place(8,4,'loot','crystal'),
      place(10,6,'monsters','webwalker'),place(10,3,'monsters','sentinel'),
      ...[3,4,5,6,9,10,11,12,13,14].map(x => wall(x,2)),
      ...[2,3,4,5,6,10,11,12,13,14].map(x => wall(x,7))
    ]
  };
  return config;
}

function stairScenario(config) {
  config.label = 'Stairway survey';
  config.tuning.sight_radius = 8;
  const field = config.progression.levels.foothills;
  field.spawns = zeroSpawns();
  field.board = {
    width:11,height:11,seed:null,start:{x:5,y:5},exit:{x:8,y:5},
    placements:[
      place(4,4,'monsters','webwalker'),place(6,4,'monsters','burrower'),
      place(7,6,'monsters','sentinel'),place(5,6,'loot','cache'),
      place(3,5,'loot','nugget'),place(5,3,'loot','crystal'),
      wall(3,3),wall(7,3),wall(3,7),wall(4,7)
    ]
  };
  for (const monster of Object.values(config.monsters)) monster.behavior = 'stationary';
  return config;
}

async function until(page, selector, text) {
  await page.waitForFunction(([selector,text]) => document.querySelector(selector)?.textContent.includes(text),[selector,text]);
}

async function capture(page,name) {
  await page.evaluate(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))));
  await page.screenshot({path:path.join(proofDir,`${name}.png`),animations:'disabled'});
}

async function point(page,x,y,options) {
  const box = await page.locator('#surface').boundingBox();
  assert.ok(box);
  await page.mouse.click(box.x+(x+.5)*48,box.y+(y+.5)*48,options);
}

async function right(page,n) {
  for (let i=0;i<n;i++) await page.keyboard.press('ArrowRight');
}

async function main() {
  await fs.mkdir(proofDir,{recursive:true});
  const browser = await chromium.launch({executablePath:process.env.CHROMIUM || undefined});
  const errors = [];
  try {
    const page = await browser.newPage({viewport:{width:1440,height:940},deviceScaleFactor:2});
    page.on('pageerror',error => errors.push(error.message));
    await page.goto(base);
    await until(page,'#stage','Floor 1');
    await capture(page,'01-bundled-start');
    await page.getByRole('button',{name:'Sound on'}).click();
    assert.equal(await page.locator('#sound').getAttribute('aria-pressed'),'true');
    await page.getByRole('button',{name:'Sound off'}).click();
    assert.equal(await page.locator('#sound').getAttribute('aria-pressed'),'false');
    const config = scenario(JSON.parse(await fs.readFile(path.join(root,'config/presets/adventure-classic.json'),'utf8')));
    const envelope = {format:'treasure-hunt-config-v1',config:JSON.stringify(config,null,2),seed:fixtureSeed};
    await page.getByRole('button',{name:'Customizer Live'}).click();
    await page.locator('#import-config').setInputFiles({
      name:'proof-config.json',mimeType:'application/json',buffer:Buffer.from(JSON.stringify(envelope))
    });
    await until(page,'#config-notice','Applied');
    await page.getByRole('button',{name:'Close customizer'}).click();
    assert.equal(await page.locator('#seed-label').textContent(), `Seed ${fixtureSeed}`);
    await point(page,2,5);
    await until(page,'#notice','column 3, row 6');
    await point(page,3,6,{button:'right'});
    await until(page,'#notice','Danger marked');
    await page.getByRole('button',{name:/Prospecting pick/}).click();
    const surface = await page.locator('#surface').boundingBox();
    await page.mouse.move(surface.x+3.5*48,surface.y+5.5*48);
    await capture(page,'02-pick-target-and-flag');
    await point(page,3,5);
    await until(page,'#notice','Prospecting pick used');
    await until(page,'[data-tool=pick]','1/8');
    await right(page,1);
    await page.keyboard.press('2');
    await point(page,4,5);
    await until(page,'#notice','Demolition charge used');
    await until(page,'[data-tool=charge]','0/8');
    await capture(page,'03-blast');
    await right(page,4);
    await until(page,'#notice','Lost 1 heart');
    assert.match(await page.locator('#stats').innerText(),/♥♥♡/);
    await capture(page,'04-sprung-trap');
    await page.keyboard.press('Shift+ArrowUp');
    await until(page,'#notice','column 8, row 5');
    await capture(page,'10-circular-lamp-and-keyboard-target');

    const falloff = await page.locator('#board').evaluate(board => {
      const ctx = board.getContext('2d');
      const scale = board.width/board.clientWidth;
      const sample = (x,y) => {
        const pixels = ctx.getImageData(x*scale,y*scale,8*scale,8*scale).data;
        let red = 0, blue = 0;
        for (let i=0;i<pixels.length;i+=4) { red += pixels[i]; blue += pixels[i+2]; }
        return {mean:(red+blue)/(pixels.length/2), warmth:red-blue};
      };
      return {inside:sample(340,260),outside:sample(690,260)};
    });
    assert.ok(falloff.inside.mean > falloff.outside.mean*3,JSON.stringify(falloff));
    assert.ok(falloff.inside.warmth > 0 && falloff.outside.warmth < 0,JSON.stringify(falloff));
    await page.keyboard.press('ArrowUp');
    await until(page,'#notice','column 8, row 5');
    await page.keyboard.press('Shift+ArrowLeft');
    await until(page,'#notice','column 7, row 5');
    await capture(page,'11-north-facing-and-new-target');
    await page.keyboard.press('ArrowDown');
    await right(page,11);
    await until(page,'#shop-title','Mummy provisions');
    await capture(page,'05-mummy-shop');
    await page.locator('[data-offer=pick]').click();
    await until(page,'#shop-notice','Paid 12 gold');
    await page.getByRole('button',{name:'Continue expedition'}).click();
    await until(page,'#stage','Floor 2');
    await capture(page,'06-next-floor');
    await right(page,4);
    await until(page,'#notice','Collected Ore nugget');
    await page.getByRole('button',{name:'Customizer Live'}).click();
    await page.getByRole('checkbox',{name:'Fog of war'}).uncheck();
    await until(page,'#config-notice','Applied to the current expedition');
    await capture(page,'07-live-customizer');
    await page.getByRole('checkbox',{name:'Timer enabled'}).uncheck();
    await until(page,'#config-notice','Applied to the current expedition');
    const download = page.waitForEvent('download');
    await page.getByRole('button',{name:'Export JSON + seed'}).click();
    const exported = JSON.parse(await fs.readFile(await (await download).path(),'utf8'));
    assert.equal(exported.seed,fixtureSeed);
    assert.equal(JSON.parse(exported.config).rules.fog_of_war,false);
    assert.equal(JSON.parse(exported.config).rules.timer_enabled,false);
    await page.getByRole('button',{name:'Close customizer'}).click();
    assert.match(await page.locator('#viewport').getAttribute('aria-label'), /column 6, row 5/);
    assert.doesNotMatch(await page.locator('#stats').innerText(),/Elapsed/);
    await page.locator('#viewport').focus();
    await right(page,11);
    await until(page,'#stage','Won');
    await capture(page,'08-expedition-complete');

    await page.getByRole('button',{name:'Customizer Live'}).click();
    await page.getByRole('checkbox',{name:'Tools enabled',exact:true}).uncheck();
    await until(page,'#config-notice','cannot be replayed');
    await page.getByRole('button',{name:'Close customizer'}).click();
    await until(page,'#stage','Won');
    await page.getByRole('button',{name:'Customizer Live'}).click();
    await page.locator('#preset').selectOption('minesweeper-pure');
    await page.getByRole('button',{name:'Apply & start fresh'}).click();
    await until(page,'#board-size','16 × 16');
    await page.locator('#viewport').focus();
    await page.keyboard.press('ArrowRight');
    await page.keyboard.press('Enter');
    assert.doesNotMatch(await page.locator('#notice').innerText(),/Choose a tile to begin/);

    const stairs = stairScenario(JSON.parse(await fs.readFile(path.join(root,'config/presets/adventure-classic.json'),'utf8')));
    await page.goto(base);
    await until(page,'#stage','Floor 1');
    await page.getByRole('button',{name:'Customizer Live'}).click();
    await page.locator('#import-config').setInputFiles({
      name:'proof-stairway.json',mimeType:'application/json',buffer:Buffer.from(JSON.stringify(stairs))
    });
    await until(page,'#config-notice','Applied');
    await page.getByRole('button',{name:'Close customizer'}).click();
    await point(page,5,5);
    await page.keyboard.press('ArrowRight');
    await page.keyboard.press('ArrowDown');
    await page.keyboard.press('ArrowDown');
    await page.keyboard.press('Shift+ArrowRight');
    await page.keyboard.press('Shift+ArrowRight');
    await page.keyboard.press('Shift+ArrowUp');
    await page.keyboard.press('Shift+ArrowUp');
    await until(page,'#notice','Exit stairs');
    await capture(page,'12-stairways-and-creatures');

    await page.goto(base);
    await until(page,'#stage','Floor 1');
    await page.locator('#open-custom').click();
    await page.locator('#import-config').setInputFiles({
      name:'proof-full-map.json',mimeType:'application/json',
      buffer:Buffer.from(JSON.stringify(scenario(JSON.parse(await fs.readFile(
        path.join(root,'config/presets/adventure-classic.json'),'utf8')))))
    });
    await until(page,'#config-notice','Applied');
    await page.getByRole('button',{name:'Close customizer'}).click();
    await page.locator('#viewport').focus();
    await page.keyboard.press('ArrowRight');
    await page.locator('#open-custom').click();
    await page.getByLabel('Lantern fog', {exact:true}).uncheck();
    await until(page, '#board-size', 'Full map');
    await page.getByLabel('Full map cell limit').fill('100');
    await page.getByLabel('Full map cell limit').press('Tab');
    await until(page, '#board-size', 'Full map exceeds cell limit');
    await page.getByLabel('Full map cell limit').fill('220');
    await page.getByLabel('Full map cell limit').press('Tab');
    await page.waitForFunction(() => document.getElementById('board-size').textContent.endsWith(' · Full map'));
    await page.getByRole('button',{name:'Close customizer'}).click();
    assert(await page.locator('#viewport').evaluate(el =>
      el.scrollWidth <= el.clientWidth && el.scrollHeight <= el.clientHeight));
    await capture(page,'13-full-map');
    await page.locator('#open-custom').click();
    await page.getByLabel('Lantern fog', {exact:true}).check();
    await until(page, '#board-size', '20 × 11');
    await page.waitForFunction(() => !document.getElementById('board-size').textContent.includes('Full map'));
    await page.getByRole('button',{name:'Close customizer'}).click();
    const mobile = await browser.newPage({...devices['Pixel 7'],defaultBrowserType:'chromium'});
    mobile.on('pageerror',error => errors.push(error.message));
    await mobile.goto(base);
    await until(mobile,'#stage','Floor 1');
    await mobile.getByRole('button',{name:'Flag mode'}).tap();
    await mobile.locator('#viewport').evaluate(element => {
      element.scrollTo(0,0);
      element.scrollIntoView({block:'center'});
    });
    const board = await mobile.locator('#surface').boundingBox();
    await mobile.touchscreen.tap(board.x+24,board.y+24);
    await until(mobile,'#notice','Danger marked');
    assert.equal(await mobile.locator('#flag').getAttribute('aria-pressed'),'true');
    assert.equal(await mobile.evaluate(() => document.documentElement.scrollWidth <= innerWidth),true);
    await capture(mobile,'09-touch-flag');
    assert.deepEqual(errors,[]);
    console.log(`Chromium ${browser.version()} verified the expedition, rule changes, JSON round-trip and touch flag.`);
  } finally {
    await browser.close();
  }
}

main().catch(error => { console.error(error); process.exitCode = 1; });
