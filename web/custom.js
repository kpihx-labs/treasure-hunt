import { showPiDialog } from './pi-shell.js';
import { slider, transfer } from './settings.js';

const $ = id => document.getElementById(id);
export const humanize = id => id.replaceAll('_', ' ').replaceAll('-', ' ').replace(/^./, c => c.toUpperCase());
const goals = ['reach_exit','reveal_safe','collect_currency','defeat_all_monsters','survive','disabled'];

export function customizer(presets, apply, onOpen) {
  let draft, seed, text, preset;
  let delay;
  const dialog = $('custom');
  const menu = $('preset');
  for (const [id, source] of Object.entries(presets)) {
    menu.add(new Option(JSON.parse(source).label, id));
  }

  function report(message) { $('config-notice').textContent = message; }

  function commit(fresh = false) {
    clearTimeout(delay);
    try {
      apply(text, seed.trim(), !fresh);
      report(fresh ? 'New expedition started.' : 'Applied to the current expedition.');
      if (fresh) dialog.close();
    } catch (error) {
      report(error.message);
    }
  }

  function replace(source, nextSeed, nextPreset = '') {
    const next = JSON.parse(source);
    if (!next || typeof next !== 'object' || Array.isArray(next)) throw new Error('Expected a configuration object.');
    if (!next.rules || !next.tuning) throw new Error('Configuration requires rules and tuning.');
    draft = next;
    text = source;
    seed = String(nextSeed);
    preset = nextPreset;
    render();
  }

  function edited() {
    report('Validating changes…');
    text = JSON.stringify(draft, null, 2);
    preset = menu.value = '';
    clearTimeout(delay);
    delay = setTimeout(() => commit(), 250);
  }

  function section(title, open = false, parent = $('config-fields')) {
    const details = document.createElement('details');
    const summary = document.createElement('summary');
    const row = document.createElement('div');
    details.open = open;
    summary.textContent = title;
    row.className = 'config-row';
    details.append(summary,row);
    parent.append(details);
    return row;
  }

  function field(row, object, key, title, type = typeof object[key], fallback) {
    const label = document.createElement('label');
    const caption = document.createElement('span');
    const input = document.createElement('input');
    caption.textContent = title;
    if (type === 'boolean') {
      label.className = 'check';
      input.type = 'checkbox';
      input.setAttribute('role', 'switch');
      input.checked = (object[key] ?? fallback) === true;
    } else {
      input.type = 'number';
      input.min = '0';
      input.step = '1';
      input.value = object[key] ?? fallback ?? '';
    }
    input.onchange = () => {
      object[key] = type === 'boolean' ? input.checked : (input.value ? input.valueAsNumber : null);
      edited();
    };
    label.append(input.type === 'checkbox' ? input : caption,input.type === 'checkbox' ? caption : input);
    row.append(label);
  }

  function goal(row, object, inherited = false) {
    const label = document.createElement('label');
    label.textContent = 'Win condition';
    const select = document.createElement('select');
    if (inherited) select.add(new Option('Inherit expedition rule', ''));
    for (const kind of goals) select.add(new Option(humanize(kind), kind));
    select.value = object.win_condition?.kind ?? '';
    select.onchange = () => {
      const kind = select.value;
      object.win_condition = kind ? {kind} : null;
      if (kind === 'collect_currency') object.win_condition.amount = 100;
      if (kind === 'survive') object.win_condition.turns = 20;
      edited();
      render();
    };
    label.append(select);
    row.append(label);
    for (const key of ['amount','turns']) {
      if (key in (object.win_condition ?? {})) field(row,object.win_condition,key,humanize(key));
    }
  }

  function render() {
    const open = new Set([...$('config-fields').querySelectorAll('details[open] > summary')].map(e => e.textContent));
    menu.value = preset;
    $('seed').value = seed;
    $('config-fields').replaceChildren();
    const rules = draft.rules;
    const essentials = document.createElement('div');
    essentials.className = 'config-row';
    $('config-fields').append(essentials);
    field(essentials, rules, 'lantern_fog_enabled', 'Lantern fog', 'boolean', true);
    goal(essentials, rules);
    slider(essentials, 'Lantern radius', draft.tuning.sight_radius, 1, 200, 1, value => {
      draft.tuning.sight_radius = value;
      edited();
    });
    const row = section('Expedition rules', open.has('Expedition rules'));
    for (const key of ruleKeys) field(row,rules,key,humanize(key),'boolean');
    const tuning = section('Hearts & tuning',open.has('Hearts & tuning'));
    field(tuning, draft.tuning, 'max_full_reveal_cells', 'Full map cell limit', 'number', 1200);
    for (const [key,value] of Object.entries(draft.tuning)) {
      if (!['max_full_reveal_cells', 'sight_radius'].includes(key) && ['boolean','number'].includes(typeof value)) {
        field(tuning,draft.tuning,key,humanize(key));
      }
    }
    const fieldsGroup = section('Fields', open.has('Fields'));
    fieldsGroup.className = 'config-group';
    for (const [id, level] of Object.entries(draft.progression?.levels ?? {})) {
      const title = `Field · ${level.label ?? id}`;
      const fields = section(title,open.has(title),fieldsGroup);
      goal(fields,level,true);
      field(fields,level,'timer_seconds','Time limit (seconds)','number');
      const theme = document.createElement('select');
      for (const [key, style] of Object.entries(draft.themes ?? {})) {
        theme.add(new Option(style.label ?? humanize(key), key));
      }
      theme.value = level.theme;
      theme.onchange = () => { level.theme = theme.value; edited(); };
      const label = document.createElement('label');
      label.append('Field theme', theme);
      fields.append(label);
      if (!level.board) continue;
      for (const key of ['width','height']) field(fields,level.board,key,humanize(key));
      for (const name of ['start','exit']) {
        for (const key of ['x','y']) if (level.board[name]) field(fields,level.board[name],key,`${humanize(name)} ${key.toUpperCase()}`);
      }
      for (const group of ['traps','obstacles','monsters','loot']) {
        const counts = level.spawns?.[group];
        if (!counts) continue;
        for (const [entity,item] of Object.entries(draft[group] ?? {})) {
          // A blank number is converted to zero for absent spawn entries.
          if (!(entity in counts)) {
            const count = document.createElement('label');
            count.textContent = `${humanize(group)} · ${item.label}`;
            const input = document.createElement('input');
            input.type = 'number';
            input.min = '0';
            input.value = '0';
            input.onchange = () => { counts[entity] = input.valueAsNumber || 0; edited(); };
            count.append(input);
            fields.append(count);
          } else field(fields,counts,entity,`${humanize(group)} · ${item.label}`);
        }
      }
    }
    for (const group of ['tools','traps','obstacles','monsters','loot','shops']) {
      const entries = Object.entries(draft[group] ?? {});
      if (!entries.length) continue;
      const name = humanize(group);
      const groupFields = section(name, open.has(name));
      groupFields.className = 'config-group';
      for (const [id,item] of entries) {
        const title = item.label ?? humanize(id);
        const fields = section(title,open.has(title),groupFields);
        for (const [key,value] of Object.entries(item)) {
          if (['boolean','number'].includes(typeof value)) field(fields,item,key,humanize(key));
        }
        for (const offer of Object.values(item.offers ?? {})) {
          field(fields,offer,'enabled',offer.label,'boolean');
        }
      }
    }
  }

  const ruleKeys = Object.keys(JSON.parse(Object.values(presets)[0]).rules).filter(key => !['win_condition', 'lantern_fog_enabled'].includes(key));
  const openDialog = () => {
    onOpen();
    if (document.querySelector('dialog[open]')) dialog.showModal();
    else void showPiDialog(dialog, 'shape:torch');
  };
  $('open-custom').onclick = openDialog;
  $('shop-custom').onclick = openDialog;
  $('close-custom').onclick = () => dialog.close();
  menu.onchange = () => {
    const source = presets[menu.value];
    if (!source) return;
    replace(source, JSON.parse(source).tuning.default_seed ?? seed, menu.value);
    commit();
  };
  $('seed').onchange = e => { seed = e.target.value; commit(); };
  $('apply-fresh').onclick = () => {
    seed = $('seed').value;
    commit(true);
  };
  transfer($('settings-transfer'), data => {
    if (!dialog.open) return;
    if (data?.format === 'treasure-hunt-config-v1' && typeof data.config === 'string') {
      replace(data.config, data.seed);
    } else replace(JSON.stringify(data), data?.tuning?.default_seed ?? seed);
    commit();
  }, () => ({format:'treasure-hunt-config-v1',seed:$('seed').value.trim(),config:text}),
  'treasure-hunt-config.json', report);
  return { replace };
}
