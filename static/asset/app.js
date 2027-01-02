import * as C from './calc.js?v=20270103-3';
import { memoryStore, inverse, toFile, checkFile, toOps, SETTINGS } from './store.js?v=20270103-3';
import { connect, reason } from './auth.js?v=20270103-3';

const root = document.getElementById('app');
const preview = globalThis.HOME_ASSET_SEED || null;
const { man, ymText, dayText } = C;

// 화면 조각 만들기. 글자는 모두 글자로만 들어가서 코드로 바뀔 일이 없다 -----------------
const SVG = new Set(['svg', 'g', 'path', 'line', 'circle', 'rect', 'text']);
function h(tag, props, ...kids) {
  const el = SVG.has(tag) ? document.createElementNS('http://www.w3.org/2000/svg', tag) : document.createElement(tag);
  for (const [k, v] of Object.entries(props || {})) {
    if (v == null || v === false) continue;
    if (k.startsWith('on')) el.addEventListener(k.slice(2), v);
    else if (k === 'css') el.style.cssText = v;
    else if (['value', 'checked', 'disabled', 'selected'].includes(k)) el[k] = v;
    else el.setAttribute(k, v === true ? '' : v);
  }
  el.append(...kids.flat(9).filter(k => k != null && k !== false));
  return el;
}
const btn = (text, onclick, cls = 'quiet') => h('button', { type: 'button', class: 'btn ' + cls, onclick }, text);
const uid = () => crypto.randomUUID?.().slice(0, 8) || Math.random().toString(36).slice(2, 10);

// 상태 ------------------------------------------------------------------
let store, state, gate, user;
const today = () => C.isoOf(new Date());
const thisYm = () => today().slice(0, 7);
const ui = { tab: 'home', at: null, span: 60, ym: null, base: false, extra: 30, hide: false };
try { ui.hide = localStorage.getItem('asset-hide') === '1'; } catch { /* 저장이 막힌 브라우저 */ }

const list = o => Object.entries(o).map(([id, v]) => ({ id, ...v })).sort((a, b) => (a.order ?? 1e9) - (b.order ?? 1e9) || (a.at ?? 0) - (b.at ?? 0));
const won = n => ui.hide ? '●●●●' : man(n) + '원';
const brief = n => ui.hide ? '●●●' : man(n);
const members = () => state.settings.members;
const nameOf = id => members().find(m => m.id === id)?.name || '기타';
const colorOf = id => 'c-' + (['m1', 'm2', 'm3'].includes(id) ? id : 'etc');
const assets = () => list(state.assets), plan = () => list(state.plan);
const assume = () => ({ ...C.DEFAULT_ASSUME, ...state.settings.assume });
const opts = () => ({ assets: assets(), saves: plan().filter(i => i.kind === 'save'), short: Math.max(0, -C.flow(plan()).left), assume: assume(), todayIso: today() });
const snapOf = all => ({ total: C.totalOf(all), owners: C.byOwner(all, members()), date: today() });

// 바꾸기: 화면에 바로 보이고, 되돌릴 수 있다 ----------------------------------------
function change(ops, message, undoable = true) {
  if (ops.some(o => o.col === 'assets')) {
    const next = { ...state.assets };
    for (const o of ops) if (o.col === 'assets') { if (o.data) next[o.id] = o.data; else delete next[o.id]; }
    ops = [...ops, { col: 'snapshots', id: thisYm(), data: snapOf(list(next)) }];
  }
  const back = inverse(state, ops);
  send(ops);
  if (message) toast(message, undoable && (() => { send(back); toast('되돌렸어요'); }));
}
const send = ops => store.commit(ops).catch(e => toast(e?.code === 'permission-denied' ? '저장할 권한이 없어요. 로그인을 다시 해 주세요.' : '저장하지 못했어요. 인터넷 연결을 확인해 주세요.'));

let toastTimer;
function toast(text, undo) {
  document.querySelector('.toast')?.remove();
  clearTimeout(toastTimer);
  const el = h('div', { class: 'toast', role: 'status' }, text, undo && h('button', { type: 'button', onclick: () => { el.remove(); undo(); } }, '되돌리기'));
  document.body.append(el);
  toastTimer = setTimeout(() => el.remove(), undo ? 8000 : 4000);
}

// 달이 바뀌면 지난달 기록과 이번 달 총액을 저절로 남긴다 ---------------------------------
let filled = '';
function fillMonths() {
  const ym = thisYm();
  if (filled === ym || !state.settings) return;
  filled = ym;
  const ops = [], items = plan();
  if (items.length) {
    const last = Object.keys(state.months).sort().at(-1);
    let m = last && last < ym ? C.addMonths(last, 1) : ym;
    if (C.monthsBetween(m, ym) > 24) m = ym;
    for (; m <= ym; m = C.addMonths(m, 1)) if (!state.months[m]) ops.push({ col: 'months', id: m, data: { items: items.map(strip), applied: null } });
  }
  if (!state.snapshots[ym] && assets().length) ops.push({ col: 'snapshots', id: ym, data: snapOf(assets()) });
  return ops.length ? send(ops) : null;
}
// 매달 1일이 지나 처음 열릴 때, 아직 안 더한 달의 저축을 차례로 자산에 더한다
let adding = false;
async function monthly() {
  if (adding || !state?.ready || !state.settings) return;
  adding = true;
  try {
    await fillMonths();
    const all = { ...state.assets }; let sum = 0, last;
    for (let m = C.AUTO_FROM; m <= thisYm(); m = C.addMonths(m, 1)) {
      const rec = state?.months[m];
      if (!rec || rec.applied || rec.skip) continue;
      const r = await store.addSaves(m, members());
      if (!r) continue;
      Object.assign(all, r.assets);
      if (m === thisYm() || !state.snapshots[m]) await send([{ col: 'snapshots', id: m, data: { ...snapOf(list(all)), date: m === thisYm() ? today() : m + '-01' } }]);
      const n = Object.values(r.applied).reduce((s, x) => s + x, 0);
      if (n) { sum += n; last = m; }
    }
    if (sum) toast(`${+last.slice(5)}월 저축까지 ${won(sum)}을 자산에 더했어요`);
  } catch (e) { console.error(e); /* 인터넷이 끊겼으면 다음에 열 때 다시 한다 */ } finally { adding = false; }
}
setInterval(monthly, 600000);
document.addEventListener('visibilitychange', () => { if (!document.hidden) monthly(); });
const strip = ({ by, at, ...x }) => x;

// 전체 그리기 ---------------------------------------------------------------
const TABS = [['home', '한눈에'], ['assets', '자산'], ['month', '월급·저축'], ['future', '앞으로']];
function go(tab) { ui.tab = tab; draw(); scrollTo(0, 0); }
function draw() {
  if (!state) return;
  if (!state.settings) return first();
  const total = C.totalOf(assets());
  const top = h('div', { class: 'top wrap' }, h('h1', {}, '우리집 자산'),
    h('nav', { class: 'tabs', 'aria-label': '메뉴' }, TABS.map(([id, t]) => h('button', { type: 'button', 'aria-current': ui.tab === id && 'page', onclick: () => go(id) }, t))),
    h('button', { type: 'button', 'aria-pressed': String(ui.hide), onclick: () => { ui.hide = !ui.hide; try { localStorage.setItem('asset-hide', ui.hide ? '1' : ''); } catch { /* 무시 */ } draw(); } }, ui.hide ? '금액 보기' : '금액 가리기'),
    h('button', { type: 'button', onclick: settingsForm }, '설정'));
  const [cover, page] = { home, assets: assetsPage, month: monthPage, future: futurePage }[ui.tab](total);
  root.replaceChildren(...[
    preview && h('p', { class: 'bar' }, '미리보기예요. 마음껏 눌러 보세요. 새로 열면 처음으로 돌아가요.'),
    h('header', { class: 'cover' }, top, h('div', { class: 'wrap' }, cover)),
    h('main', {}, page)].filter(Boolean));
  root.querySelectorAll('.chart').forEach(el => el.paint());
}
const slim = total => h('p', { class: 'slim' }, h('strong', {}, won(total)), h('span', {}, '지금 우리집 자산'));
addEventListener('resize', () => root.querySelectorAll('.chart').forEach(el => el.paint()));

// 한눈에 -------------------------------------------------------------------
function home(total) {
  const rows = C.project({ ...opts(), months: 120 });
  // 직접 고르기 전에는 다음 1억을 모으는 달을 보여 준다
  if (!ui.picked) {
    const next = (Math.floor(total / 10000) + 1) * 10000;
    ui.at = rows.find(r => r.m && r.total >= next)?.m ?? 12;
    if (ui.at > ui.span) ui.span = 120;
  }
  const when = h('span', { class: 'pick' }), sum = h('strong'), why = h('p', { class: 'small' });
  const range = h('input', { type: 'range', min: 1, max: ui.span, 'aria-label': '언제까지', oninput: e => choose(+e.target.value) });
  range.value = ui.at;
  const graph = chart({ lines: [{ rows: rows.slice(0, ui.span + 1) }], past: true, onpick: m => choose(m) });
  const choose = m => { ui.picked = true; pick(m); };
  function pick(m) {
    ui.at = Math.max(1, Math.min(ui.span, m));
    const r = rows[ui.at];
    when.textContent = ymText(r.ym); sum.textContent = won(r.total);
    why.textContent = `저축 ${won(r.put)}, 이자 ${won(Math.round(r.interest))}이 더해져요`;
    range.value = ui.at; range.setAttribute('aria-valuetext', `${ymText(r.ym)}, ${won(r.total)}`);
    graph.move(ui.at);
  }
  const cover = [
    h('div', { class: 'now' },
      h('div', {}, h('p', {}, '지금 우리집 자산'), h('strong', {}, won(total))),
      h('div', { class: 'then' }, h('p', {}, '이대로 가면 ', when, '에는'), sum, why)),
    graph,
    h('div', { class: 'scrub' },
      h('button', { type: 'button', 'aria-label': '한 달 앞', onclick: () => choose(ui.at - 1) }, '‹'), range,
      h('button', { type: 'button', 'aria-label': '한 달 뒤', onclick: () => choose(ui.at + 1) }, '›'),
      h('div', { class: 'span' }, [[36, '3년'], [60, '5년'], [120, '10년']].map(([n, t]) => h('button', { type: 'button', class: 'btn', css: 'border:0;color:inherit;font-weight:500', 'aria-pressed': String(ui.span === n), onclick: () => { ui.span = n; ui.picked = true; ui.at = Math.min(ui.at, n); draw(); } }, t))))];
  pick(ui.at);

  const own = C.byOwner(assets(), members());
  const owners = [...members().map(m => m.id), 'etc'].filter(id => own[id] > 0 || id !== 'etc');
  const f = C.flow(currentMonth().items), kinds = C.KINDS.map(k => ({ ...k, sum: C.counted(assets()).filter(a => a.kind === k.id).reduce((s, a) => s + a.amount, 0) })).filter(k => k.sum && !k.debt).sort((a, b) => b.sum - a.sum);
  const cash = kinds.find(k => k.id === 'cash')?.sum || 0, spend = C.flow(plan()), out = spend.home + spend.out;
  const todo = C.todos({ assets: assets(), plan: plan(), todayIso: today(), setup: needSetup() });
  const gross = kinds.reduce((s, k) => s + k.sum, 0), share = n => { const r = n / gross * 100; return r < 1 ? r.toFixed(1) + '%' : Math.round(r) + '%'; };
  return [cover, h('div', { class: 'wrap two' },
    gross > 0 && h('section', { class: 'wide' }, h('div', { class: 'head' }, h('h2', {}, '자산 비중')),
      split(kinds.map(k => ({ cls: 'k-' + k.id, name: k.name, n: k.sum, dark: ['cash', 'note', 'stock'].includes(k.id) }))),
      h('ul', { class: 'key cols' }, kinds.map(k => h('li', {}, h('i', { class: 'chip k-' + k.id }), k.name, h('span', { class: 'num' }, won(k.sum)), h('span', { class: 'pct' }, share(k.sum))))),
      gross !== total && h('p', { class: 'help', css: 'margin-top:8px' }, `대출 ${won(gross - total)}을 빼기 전 금액이에요.`)),
    todo.length > 0 && h('section', { class: 'wide' }, h('div', { class: 'head' }, h('h2', {}, '챙길 것')),
      h('ul', { class: 'todo' }, todo.map(t => h('li', {}, h('button', { type: 'button', class: t.level > 1 && 'hot', onclick: () => doTodo(t) }, h('b', {}, t.title, t.amount ? ` (${won(t.amount)})` : ''), h('span', { class: 'soft small' }, t.body)))))),
    h('section', {}, h('div', { class: 'head' }, h('h2', {}, '누가 얼마')),
      split(owners.map(id => ({ cls: colorOf(id), name: nameOf(id), n: own[id], dark: id !== 'm1' }))),
      h('ul', { class: 'key' }, owners.map(id => h('li', {}, h('i', { class: 'chip ' + colorOf(id) }), nameOf(id), h('span', { class: 'num' }, won(own[id])))))),
    h('section', {}, h('div', { class: 'head' }, h('h2', {}, `${+thisYm().slice(5)}월 월급은 이렇게`)),
      flowSplit(f), flowKey(f)),
    h('section', { class: 'wide' }, h('div', { class: 'head' }, h('h2', {}, '우리집 체력')),
      h('ul', { class: 'key cols' },
        h('li', {}, '월급에서 모으는 비율', h('span', { class: 'num' }, `${Math.round(f.rate * 100)}%`)),
        out > 0 && h('li', {}, '현금으로 버틸 수 있는 기간', h('span', { class: 'num' }, `${(cash / out).toFixed(1)}달`)),
        h('li', {}, '1년 예상 이자(세금 뺀 값)', h('span', { class: 'num' }, won(Math.round(C.yearInterest(assets(), assume()))))),
      )))];
}
function split(parts, over) {
  const all = parts.reduce((s, p) => s + Math.max(0, p.n), 0);
  return h('div', { class: 'split', role: 'img', 'aria-label': parts.map(p => `${p.name} ${Math.round(p.n / all * 100)}%`).join(', ') },
    parts.filter(p => p.n > 0).map(p => { const r = p.n / all * 100; return h('i', { class: `${p.cls}${p.dark ? ' dark' : ''}`, css: `width:${r}%`, title: `${p.name} ${won(p.n)} (${Math.round(r)}%)` }, r >= 11 && !over ? `${Math.round(r)}%` : ''); }));
}
const flowSplit = f => split([{ cls: 'c-home', name: '주거비', n: f.home }, { cls: 'c-out', name: '지출', n: f.out, dark: true }, { cls: 'c-save', name: '저축', n: f.save }, { cls: 'c-left', name: '남는 돈', n: f.left, dark: true }], f.left < 0);
const flowKey = f => h('ul', { class: 'key' }, [['c-home', '주거비', f.home], ['c-out', '지출', f.out], ['c-save', '저축', f.save], ['c-left', f.left < 0 ? '모자란 돈' : '남는 돈', f.left]].map(([c, t, n]) => h('li', {}, h('i', { class: 'chip ' + c }), t, h('span', { class: 'num' + (n < 0 ? ' minus' : '') }, won(n)))));
function doTodo(t) {
  if (t.type === 'asset') return assetForm(state.assets[t.target] && { id: t.target, ...state.assets[t.target] });
  if (t.type === 'debt') return assetForm(null, { kind: 'debt', name: '대출' });
  if (t.type === 'setup') return setupForm();
  if (t.type === 'month') { ui.base = true; return go('month'); }
  const s = { id: t.target, ...state.plan[t.target] };
  assetForm(null, { name: s.name, kind: 'saving', taxFree: /미래적금|도약/.test(s.name) }, id => [{ col: 'plan', id: s.id, data: { ...strip(state.plan[s.id]), asset: id } }, ...monthLink(s.id, id)]);
}
const monthLink = (item, asset) => { const m = state.months[thisYm()]; return m ? [{ col: 'months', id: thisYm(), data: { ...strip(m), items: m.items.map(i => i.id === item ? { ...i, asset } : i) } }] : []; };

// 그래프 --------------------------------------------------------------------
function chart({ lines, past, onpick, goals = [] }) {
  const el = h('div', { class: 'chart', 'aria-hidden': 'true' });
  let X, Y, marks, W, pastRows = [];
  const H = () => (W < 560 ? 190 : 240);
  if (past) {
    const now = thisYm();
    pastRows = Object.entries(state.snapshots).filter(([ym]) => ym < now).sort().slice(-24).map(([ym, s]) => ({ m: C.monthsBetween(now, ym), ym, total: s.total }));
  }
  el.paint = () => {
    W = el.clientWidth; if (!W) return;
    const all = [...pastRows, ...lines.flatMap(l => l.rows)];
    const m0 = pastRows[0]?.m ?? 0, m1 = lines[0].rows.at(-1).m;
    const lo = Math.min(...all.map(r => r.total)), hi = Math.max(...all.map(r => r.total));
    const step = [500, 1000, 2500, 5000, 10000, 20000, 50000, 100000].find(s => (hi - lo * .9) / s <= 4) || 200000;
    const y0 = Math.floor(lo * .97 / step) * step, y1 = Math.ceil(hi * 1.01 / step) * step, height = H();
    X = m => 6 + (m - m0) / (m1 - m0 || 1) * (W - 14); Y = v => height - 22 - (v - y0) / (y1 - y0) * (height - 40);
    const path = rows => rows.map((r, i) => `${i ? 'L' : 'M'}${X(r.m).toFixed(1)} ${Y(r.total).toFixed(1)}`).join('');
    const svg = h('svg', { viewBox: `0 0 ${W} ${height}`, height });
    for (let v = y0; v <= y1 + 1; v += step) svg.append(h('line', { class: 'grid', x1: 0, x2: W, y1: Y(v), y2: Y(v) }), h('text', { x: 0, y: Y(v) - 4 }, ui.hide ? '' : v ? man(v) : '0'));
    const now = thisYm(), months = m1 - m0, every = months <= 40 ? 1 : months <= 84 ? 1 : 2;
    for (let m = m0; m <= m1; m++) { const ym = C.addMonths(now, m); if (ym.endsWith('-01') && m > m0 + 1 && (+ym.slice(0, 4) - +now.slice(0, 4)) % every === 0 && X(m) < W - 22) svg.append(h('text', { x: X(m), y: height - 4, 'text-anchor': 'middle' }, ym.slice(0, 4))); }
    for (const g of goals) if (g.amount < y1 && g.amount > y0) svg.append(h('line', { class: 'goal', x1: 0, x2: W, y1: Y(g.amount), y2: Y(g.amount) }), h('text', { x: W, y: Y(g.amount) - 5, 'text-anchor': 'end' }, ui.hide ? g.name : `${g.name} ${man(g.amount)}`));
    const main = lines[0].rows;
    svg.append(h('path', { class: 'area', d: `${path([...pastRows, ...main])}L${X(m1)} ${Y(y0)}L${X(m0)} ${Y(y0)}Z` }));
    for (const l of lines.slice(1)) svg.append(h('path', { class: 'path base', d: path(l.rows) }));
    svg.append(h('path', { class: 'path', d: path([...pastRows, ...main]) }), h('circle', { class: 'dot now-dot', cx: X(0), cy: Y(main[0].total), r: 5 }));
    marks = [h('line', { class: 'cursor', y1: 8, y2: height - 22 }), ...lines.map((l, i) => h('circle', { class: 'dot' + (i ? ' base' : ''), r: 7 - i })).reverse()];
    svg.append(...marks);
    el.replaceChildren(svg);
    el.move(ui.at);
  };
  el.move = m => {
    if (!marks) return;
    m = Math.max(0, Math.min(lines[0].rows.length - 1, m));
    marks[0].setAttribute('x1', X(m)); marks[0].setAttribute('x2', X(m));
    marks.slice(1).forEach((c, i) => { const r = lines[lines.length - 1 - i].rows[m]; c.setAttribute('cx', X(m)); c.setAttribute('cy', Y(r.total)); });
  };
  const at = e => { const b = el.getBoundingClientRect(), m0 = pastRows[0]?.m ?? 0, m1 = lines[0].rows.at(-1).m; onpick(Math.round(m0 + (e.clientX - b.left - 6) / (W - 14) * (m1 - m0))); };
  el.addEventListener('pointerdown', e => { el.setPointerCapture(e.pointerId); at(e); });
  el.addEventListener('pointermove', e => { if (e.buttons || e.pointerType === 'mouse') at(e); });
  return el;
}

// 자산 -----------------------------------------------------------------------
function dueText(a) {
  if (!a.due) return null;
  const d = C.daysUntil(a.due, today()), t = `${dayText(a.due)} 만기`;
  return d < 0 ? h('em', {}, `${t} 지남`) : d <= 60 ? h('em', {}, `${t}, ${d}일 남음`) : `${t}, ${d}일 남음`;
}
const assetRow = a => h('button', { type: 'button', class: 'row', onclick: () => assetForm(a) }, h('b', {}, a.name), h('span', { class: 'num' + (C.signed(a) < 0 ? ' minus' : '') }, won(C.signed(a))),
  h('span', { class: 'sub inline' }, h('span', {}, C.kindOf(a.kind).name), a.rate != null && h('span', {}, `연 ${a.rate}%`), a.due && h('span', {}, dueText(a)), a.memo && h('span', {}, a.memo)));
function assetsPage(total) {
  const all = assets(), own = C.byOwner(all, members()), groups = [...members().map(m => m.id), 'etc'], out = all.filter(a => a.excluded);
  return [slim(total), h('div', { class: 'wrap assets' },
    groups.map(id => {
      const mine = all.filter(a => !a.excluded && (groups.includes(a.owner) ? a.owner : 'etc') === id);
      if (!mine.length && id === 'etc') return null;
      return h('section', {}, h('div', { class: 'head' }, h('h2', { class: 'inline' }, h('i', { class: 'chip ' + colorOf(id) }), nameOf(id), h('span', { class: 'num' }, won(own[id]))), btn('자산 추가', () => assetForm(null, { owner: id }))),
        h('div', { class: 'rows' }, mine.length ? mine.map(assetRow) : h('p', { class: 'none' }, '아직 없어요. 통장이나 계좌를 하나씩 추가해 보세요.')));
    }),
    out.length > 0 && h('section', {}, h('div', { class: 'head' }, h('h2', {}, '총액에 넣지 않은 돈'), h('p', {}, '눌러서 "총액에 넣기"를 켜면 합계와 예상에 들어가요.')), h('div', { class: 'rows' }, out.map(assetRow))))];
}
function assetForm(a, preset = {}, more) {
  const v = a || { owner: members()[0].id, kind: 'cash', name: '', ...preset };
  form({
    title: a ? '자산 고치기' : '자산 추가', seen: a,
    body: [
      radios('owner', '누구 돈인가요', [...members().map(m => [m.id, m.name]), ['etc', '기타']], v.owner),
      text('name', '이름', v.name, { placeholder: '예: 생활비 통장', required: true }),
      money('amount', v.kind === 'debt' ? '남은 금액(만원)' : '금액(만원)', v),
      pick('kind', '종류', C.KINDS.map(k => [k.id, k.name]), v.kind),
      h('div', { class: 'pair' }, text('rate', '금리(연 %)', v.rate ?? '', { inputmode: 'decimal', placeholder: '없으면 비워요' }), text('due', '만기일', v.due ?? '', { type: 'date' })),
      text('memo', '메모', v.memo ?? ''),
      check('free', '이자에 세금이 없어요(비과세)', !!v.taxFree), check('count', '총액에 넣기', !v.excluded)],
    save(f) {
      const amount = readMoney(f.amount), rate = f.rate === '' ? null : Number(String(f.rate).replace('%', ''));
      if (rate != null && !(rate >= 0 && rate <= 100)) throw ['rate', '금리는 4.3처럼 숫자로 적어 주세요.'];
      const id = a?.id || uid();
      const data = { owner: f.owner, name: f.name.trim(), kind: f.kind, amount, formula: C.isFormula(f.amount) ? f.amount.trim() : null, rate, due: f.due || null, memo: f.memo.trim(), taxFree: f.free, excluded: !f.count, order: a?.order ?? Date.now() };
      change([{ col: 'assets', id, data }, ...(more?.(id) || [])], a ? `${data.name} 고쳤어요` : `${data.name} 추가했어요`);
    },
    remove: a && (() => change([{ col: 'assets', id: a.id, data: null }], `${a.name} 지웠어요`)),
  });
}

// 월급·저축 --------------------------------------------------------------------
const currentMonth = (ym = thisYm()) => state.months[ym] || { items: plan().map(strip), applied: null, draft: true };
const SIDE = [['in', '들어온 돈'], ['home', '주거비'], ['out', '지출'], ['save', '저축']];
function monthPage(total) {
  const ym = ui.ym ||= thisYm(), m = currentMonth(ym), items = ui.base ? plan() : m.items, f = C.flow(items);
  const first = Object.keys(state.months).sort()[0] || thisYm(), max = C.addMonths(thisYm(), 1);
  // 1일에 저절로 더해지는 저축 안내
  const added = Object.values(m.applied || {}).reduce((s, x) => s + x, 0), mon = `${+ym.slice(5)}월`, autoOn = Object.values(C.applyMonth(ym, m.items, state.assets, members()).applied).reduce((s, x) => s + x, 0);
  const note = (t, ...b) => h('div', { class: 'note' }, h('p', {}, t), ...b);
  const years = Object.entries(state.months).filter(([k]) => k <= thisYm()).sort().reverse().slice(0, 24);
  const sums = years.map(([, x]) => C.flow(x.items)).reduce((s, x) => ({ in: s.in + x.in, home: s.home + x.home, out: s.out + x.out, save: s.save + x.save, left: s.left + x.left }), { in: 0, home: 0, out: 0, save: 0, left: 0 });
  return [slim(total), h('div', { class: 'wrap two' },
    h('section', { class: 'wide' },
      h('div', { class: 'head' },
        ui.base ? h('h2', { css: 'font-size:22px' }, '매달 기본값') : h('div', { class: 'month' },
          h('button', { type: 'button', 'aria-label': '지난달', disabled: ym <= C.addMonths(first, -12), onclick: () => { ui.ym = C.addMonths(ym, -1); draw(); } }, '‹'),
          h('h2', { 'aria-live': 'polite' }, ymText(ym)),
          h('button', { type: 'button', 'aria-label': '다음 달', disabled: ym >= max, onclick: () => { ui.ym = C.addMonths(ym, 1); draw(); } }, '›')),
        h('div', { class: 'seg', role: 'group', 'aria-label': '보기' }, [[false, '달마다'], [true, '매달 기본값']].map(([b, t]) => h('button', { type: 'button', 'aria-pressed': String(ui.base === b), onclick: () => { ui.base = b; draw(); } }, t))),
        ui.base ? h('p', {}, '새 달이 되면 이 값으로 시작해요. "앞으로" 예상도 여기 적힌 저축으로 계산해요.') : m.draft && h('p', {}, '아직 기록이 없어서 기본값을 보여 드려요. 하나라도 고치면 이 달 기록으로 남아요.')),
      flowSplit(f), flowKey(f),
      ui.base ? note('매달 1일이 되면 여기 적힌 저축이 자산에 저절로 더해져요.')
        : added ? note(`${mon} 저축 ${won(added)}을 자산에 더했어요.`, btn('더한 것 빼기', () => takeBack(ym, m)))
        : ym > thisYm() ? note(`${mon} 1일이 되면 저축 ${won(autoOn)}이 자산에 저절로 더해져요.`)
        : m.applied || !autoOn ? null
        : note(m.skip ? `${mon} 저축은 자산에 더하지 않았어요.` : `${mon} 저축은 처음 적은 금액에 이미 들어 있는 걸로 봤어요. ${+C.AUTO_FROM.slice(5)}월부터는 매달 1일에 저절로 더해져요.`, btn(`${mon} 저축도 더하기`, () => applyForm(ym, m)))),
    SIDE.map(([k, t]) => h('section', {}, h('div', { class: 'head' }, h('h2', {}, t), btn('추가', () => itemForm(null, k, ym))),
      h('div', { class: 'rows' }, items.filter(i => C.sideOf(i) === k).map(i => h('button', { type: 'button', class: 'row', onclick: () => itemForm(i, k, ym) }, h('b', {}, i.name), h('span', { class: 'num' }, won(i.amount)),
        (i.memo || k === 'save') && h('span', { class: 'sub inline' }, k === 'save' && h('span', {}, state.assets[i.asset] ? `${state.assets[i.asset].name}에 쌓여요` : '연결된 자산이 없어요'), i.memo && h('span', {}, i.memo)))),
        !items.some(i => C.sideOf(i) === k) && h('p', { class: 'none' }, '아직 없어요.')),
      h('p', { class: 'sum' }, h('span', {}, '합계'), h('span', { class: 'num' }, won(f[k]))))),
    years.length > 0 && h('section', { class: 'wide' }, h('div', { class: 'head' }, h('h2', {}, '달마다 모은 기록'), h('p', {}, '새 달에 이 사이트를 열면 지난달 기록이 저절로 쌓여요.')),
      h('div', { class: 'scroll' }, h('table', {}, h('thead', {}, h('tr', {}, ['달', '들어온 돈', '주거비', '지출', '저축', '남은 돈', '저축률'].map(t => h('th', { scope: 'col' }, t)))),
        h('tbody', {}, years.map(([k, x]) => { const s = C.flow(x.items); return h('tr', { class: !ui.base && k === ym && 'on' }, h('td', {}, h('button', { type: 'button', onclick: () => { ui.ym = k; ui.base = false; draw(); scrollTo(0, 0); } }, ymText(k))), [s.in, s.home, s.out, s.save, s.left].map(n => h('td', { class: n < 0 && 'minus' }, brief(n))), h('td', {}, Math.round(s.rate * 100) + '%')); })),
        years.length > 1 && h('tfoot', {}, h('tr', {}, h('td', {}, '합계'), [sums.in, sums.home, sums.out, sums.save, sums.left].map(n => h('td', { class: n < 0 && 'minus' }, brief(n))), h('td', {}, Math.round(sums.in ? sums.save / sums.in * 100 : 0) + '%')))))))];
}
function applyForm(ym, m) {
  const r = C.applyMonth(ym, m.items, state.assets, members());
  form({
    title: `${+ym.slice(5)}월 저축 더하기`, saveText: '더하기',
    body: [h('ul', { class: 'key' }, Object.entries(r.assets).map(([id, a]) => h('li', {}, a.name, h('span', { class: 'num' }, `${won(state.assets[id]?.amount || 0)} → ${won(a.amount)}`)))), h('p', { class: 'help' }, '이미 이 달 저축까지 넣어서 금액을 적어 뒀다면 누르지 마세요. 두 번 더해져요.')],
    save: async () => {
      // 이 달 기록이 아직 없으면 먼저 만든다
      if (!state.months[ym]) { const { draft, ...rest } = m; await send([{ col: 'months', id: ym, data: rest }]); }
      try { const x = await store.addSaves(ym, members()); if (x) { toast('저축을 자산에 더했어요'); await send([{ col: 'snapshots', id: thisYm(), data: snapOf(list({ ...state.assets, ...x.assets })) }]); } } catch { toast('더하지 못했어요. 인터넷 연결을 확인해 주세요.'); }
    },
  });
}
function takeBack(ym, m) {
  const ops = Object.entries(m.applied).filter(([id]) => state.assets[id]).map(([id, n]) => ({ col: 'assets', id, data: { ...strip(state.assets[id]), amount: Math.max(0, Math.round((state.assets[id].amount - n) * 1e4) / 1e4), formula: null } }));
  change([...ops, { col: 'months', id: ym, data: { ...strip(m), applied: null, skip: true } }], '더한 만큼 뺐어요');
}
function itemForm(i, kind, ym) {
  const v = i || { kind, name: '', memo: '' }, base = ui.base;
  form({
    title: i ? `${i.name} 고치기` : { in: '들어온 돈 추가', home: '주거비 추가', out: '지출 추가', save: '저축 추가' }[kind],
    body: [
      text('name', '이름', v.name, { required: true, placeholder: { in: '예: 월급', home: '예: 대출 이자', out: '예: 관리비', save: '예: 적금' }[kind] }),
      money('amount', '금액(만원)', v),
      (kind === 'home' || kind === 'out') && radios('side', '어디에 넣을까요', [['home', '주거비'], ['out', '지출']], kind),
      kind === 'save' && pick('asset', '어느 자산에 쌓이나요', [['', '연결 안 함'], ...assets().filter(a => !C.kindOf(a.kind).debt).map(a => [a.id, `${a.name} (${nameOf(a.owner)})`])], state.assets[v.asset] ? v.asset : ''),
      text('memo', '메모', v.memo ?? ''),
      radios('where', '어디에 적용할까요', base ? [['all', '기본값과 이번 달'], ['plan', '기본값만(다음 달부터)']] : [['month', `${+ym.slice(5)}월만`], ['all', `${+ym.slice(5)}월과 매달 기본값`]], base ? 'all' : i ? 'month' : 'all')],
    save(f) {
      const amount = readMoney(f.amount), id = i?.id || uid();
      const data = { kind: f.side || kind, set: true, name: f.name.trim(), amount, formula: C.isFormula(f.amount) ? f.amount.trim() : null, memo: f.memo.trim(), order: i?.order ?? Date.now(), ...(kind === 'save' ? { asset: f.asset || null } : {}) };
      put(id, data, f.where, `${data.name} 저장했어요`);
    },
    remove: i && (f => put(i.id, null, f.where, `${i.name} 지웠어요`)),
  });
  function put(id, data, where, message) {
    const ops = [], at = base ? thisYm() : ym;
    if (where !== 'month') ops.push({ col: 'plan', id, data });
    if (where !== 'plan') {
      const { draft, ...m } = strip(currentMonth(at)), old = m.items.some(x => x.id === id);
      // 이미 자산에 더한 달의 저축을 고치면 자산도 그만큼 맞춘다
      if (m.applied && kind === 'save') {
        const was = m.items.find(x => x.id === id), fix = {}, applied = { ...m.applied };
        if (was && applied[was.asset] >= was.amount) fix[was.asset] = -was.amount;
        if (data?.asset) fix[data.asset] = (fix[data.asset] || 0) + data.amount;
        for (const [a, n] of Object.entries(fix)) if (n && state.assets[a]) { applied[a] = (applied[a] || 0) + n; ops.push({ col: 'assets', id: a, data: { ...strip(state.assets[a]), amount: Math.max(0, Math.round((state.assets[a].amount + n) * 1e4) / 1e4), formula: null } }); }
        m.applied = applied;
      }
      ops.push({ col: 'months', id: at, data: { ...m, items: !data ? m.items.filter(x => x.id !== id) : old ? m.items.map(x => x.id === id ? { ...data, id } : x) : [...m.items, { ...data, id }] } });
    }
    change(ops, message);
  }
}

// 처음 한 번 정리하기: 이자와 통신비 나누기, 미래적금 넣기 ------------------------------
const needSetup = () => !state.settings.setup && plan().length > 0 && !plan().some(i => /미래적금/.test(i.name));
function setupForm() {
  const mix = plan().find(i => i.kind === 'out' && !i.set && /이자/.test(i.name) && /통신/.test(i.name)), old = plan().filter(i => i.kind === 'save' && /도약/.test(i.name));
  const stocks = assets().filter(a => a.kind === 'stock').sort((a, b) => b.amount - a.amount);
  const next = (items, f) => {
    const out = [], n = t => { if (!String(t ?? '').trim()) return 0; const x = C.evalAmount(t); if (x == null || x < 0) throw ['', '금액은 숫자로 적어 주세요.']; return x; };
    for (const i of items) {
      if (f.old === 'drop' && old.some(o => o.id === i.id)) continue;
      if (mix && i.id === mix.id) {
        const tel = n(f.tel);
        if (tel > i.amount) throw ['tel', `통신비가 ${man(i.amount)}원보다 클 수 없어요.`];
        out.push({ ...i, kind: 'home', set: true, name: tel ? '이자' : i.name, amount: i.amount - tel, formula: null });
        if (tel) out.push({ id: i.id + 't', kind: 'out', set: true, name: '통신비', amount: tel, memo: '', order: i.order + .5 });
      } else out.push(i);
    }
    members().forEach((m, k) => { const a = n(f['new_' + m.id]); if (a) out.push({ id: 'mirae-' + m.id, kind: 'save', set: true, name: `미래적금(${m.name})`, amount: a, memo: '', asset: null, order: Date.now() + k }); });
    return out;
  };
  const line = h('p', { class: 'help', 'aria-live': 'polite', css: 'font-size:15px' });
  const tell = () => { try { const f = C.flow(next(plan(), box.read())); line.replaceChildren('이렇게 하면 매달 저축 ', h('b', {}, man(f.save) + '원'), f.left < 0 ? ', 모자란 돈 ' : ', 남는 돈 ', h('b', { class: f.left < 0 && 'minus' }, man(Math.abs(f.left)) + '원')); } catch (e) { line.textContent = e[1] || ''; } };
  const num = (name, label, value) => text(name, label, value, { inputmode: 'decimal', maxlength: 20 });
  const box = form({
    title: '한 번에 정리하기', saveText: '이대로 반영',
    body: [
      h('div', { class: 'pair' }, members().map(m => num('new_' + m.id, `${m.name} 미래적금(만원)`, 50))),
      old.length > 0 && h('div', {}, radios('old', `${old[0].name} ${man(old.reduce((s, i) => s + i.amount, 0))}원은요?`, [['drop', '빼기'], ['keep', '그대로 두기']], 'drop'), h('p', { class: 'help' }, '도약계좌와 미래적금은 한 사람이 같이 가질 수 없어요.')),
      mix && h('div', {}, num('tel', `${mix.name} ${man(mix.amount)}원 중 통신비(만원)`, ''), h('p', { class: 'help' }, '적으면 이자는 주거비, 통신비는 지출로 나눠요. 비우면 합친 채로 주거비에 넣어요.')),
      stocks.length > 0 && pick('isa', 'ISA 계좌로 바꿀 주식', [...stocks.map(a => [a.id, `${a.name} ${man(a.amount)}원 (${nameOf(a.owner)})`]), ['', '바꾸지 않기']], stocks[0].id),
      line],
    save(f) {
      const ym = thisYm(), before = plan(), after = next(before, f), { draft, ...m } = strip(currentMonth());
      const ops = after.filter(i => JSON.stringify(i) !== JSON.stringify(before.find(x => x.id === i.id))).map(({ id, ...data }) => ({ col: 'plan', id, data: strip(data) }));
      for (const i of before) if (!after.some(x => x.id === i.id)) ops.push({ col: 'plan', id: i.id, data: null });
      const isa = state.assets[f.isa];
      if (isa) ops.push({ col: 'assets', id: f.isa, data: { ...strip(isa), kind: 'isa', name: isa.name === '주식' ? 'ISA' : isa.name } });
      change([...ops, { col: 'months', id: ym, data: { ...m, items: next(m.items, f).map(strip) } }, { col: 'settings', id: 'settings', data: { ...strip(state.settings), setup: 1 } }], '모두 반영했어요');
    },
  });
  box.addEventListener('input', tell); tell();
}

// 앞으로 -----------------------------------------------------------------------
function futurePage(total) {
  const o = opts(), put = o.saves.reduce((s, i) => s + i.amount, 0), rows = C.project({ ...o, months: 120 });
  const base = (Math.floor(total / 10000) + 1) * 10000;
  const goals = [...[0, 1, 2].map(k => ({ id: null, name: man(base + k * 10000) + '원', amount: base + k * 10000 })), ...list(state.goals)].sort((a, b) => a.amount - b.amount);
  const plain = new Map(goals.map(g => [g, C.reach(o, g.amount)]));
  // 더 모으면 어떻게 되는지
  const say = h('p', { class: 'say' }), slot = h('div'), range = h('input', { type: 'range', min: 0, max: 300, step: 10, 'aria-label': '매달 더 모을 금액', oninput: e => { ui.extra = +e.target.value; what(); } });
  range.value = ui.extra;
  const body = h('tbody'), target = goals.filter(g => plain.get(g)?.m).at(-1) || goals[0];
  function what() {
    const more = C.project({ ...o, months: 60, extra: ui.extra }), a = plain.get(target), b = C.reach({ ...o, extra: ui.extra }, target.amount);
    const fast = a && b ? a.m - b.m : 0;
    say.replaceChildren('매달 ', h('b', {}, man(ui.extra) + '원'), ' 더 모으면 5년 뒤에 ', h('b', {}, won(more[60].total)), '이 돼요. ', ui.extra ? `이대로 갈 때보다 ${won(more[60].total - rows[60].total)} 많고, ${target.id ? target.name : target.name + ' 모으기'}는 ${fast > 0 ? fast + '개월 빨라져요.' : '같은 달에 끝나요.'}` : '지금 저축 그대로예요.');
    range.setAttribute('aria-valuetext', `${ui.extra}만원`);
    const g = chart({ lines: [{ rows: more }, { rows: rows.slice(0, 61) }], goals: list(state.goals), onpick: m => { ui.at = Math.max(1, Math.min(60, m)); g.move(ui.at); tell(); } });
    const tip = h('p', { class: 'small soft num', css: 'white-space:normal;min-height:3em' });
    const tell = () => { const m = Math.min(60, ui.at ?? 60); tip.textContent = `${ymText(rows[m].ym)}에는 이대로 ${won(rows[m].total)}, 더 모으면 ${won(more[m].total)}`; };
    slot.replaceChildren(g, tip); ui.at = Math.min(60, ui.at ?? 60); tell(); if (slot.isConnected) g.paint();
    body.replaceChildren(...goals.map(g => { const x = plain.get(g), y = C.reach({ ...o, extra: ui.extra }, g.amount); return h('tr', {}, h('td', {}, g.id ? h('button', { type: 'button', onclick: () => goalForm(g) }, `${g.name} (${brief(g.amount)})`) : g.name), h('td', {}, x ? (x.m ? ymText(x.ym) : '이미 모았어요') : '50년 넘게 걸려요'), h('td', {}, y ? (y.m ? ymText(y.ym) : '') : '')); }));
  }
  what();
  const year = +thisYm().slice(0, 4), ends = rows.filter(r => r.m && r.ym.endsWith('-12')).slice(0, 10);
  const dues = C.counted(assets()).filter(a => a.due && C.daysUntil(a.due, today()) >= 0).sort((a, b) => a.due < b.due ? -1 : 1);
  const as = assume();
  return [slim(total), h('div', { class: 'wrap two' },
    h('section', { class: 'wide' }, h('div', { class: 'head' }, h('h2', {}, '조금 더 모으면')), say,
      h('div', { css: 'margin:10px 0 0' }, range), slot,
      h('ul', { class: 'inline small' }, h('li', { class: 'inline' }, h('i', { class: 'chip c-save' }), '더 모을 때'), h('li', { class: 'inline' }, h('i', { class: 'chip c-etc' }), '이대로 갈 때'))),
    h('section', { class: 'wide' }, h('div', { class: 'head' }, h('h2', {}, '언제 얼마를 모으나'), btn('목표 추가', () => goalForm())),
      h('div', { class: 'scroll' }, h('table', {}, h('thead', {}, h('tr', {}, ['목표', '이대로 가면', '더 모으면'].map(t => h('th', { scope: 'col' }, t)))), body)),
      list(state.goals).filter(g => g.by).map(g => { const e = C.extraFor(o, g.amount, g.by); return e != null && h('p', { class: 'help', css: 'margin-top:10px' }, `${g.name}: ${ymText(g.by)}까지 모으려면 ${e <= 0 ? '지금 저축으로 충분해요.' : `매달 ${won(Math.ceil(e))} 더 모아야 해요.`}`); })),
    h('section', {}, h('div', { class: 'head' }, h('h2', {}, '해마다 얼마'), h('p', {}, `매달 ${won(put)}씩 모으${o.short ? `고 ${won(o.short)}이 모자랄` : '을'} 때 12월 금액이에요.`)),
      h('div', { class: 'scroll' }, h('table', {}, h('thead', {}, h('tr', {}, ['연말', '모인 돈', '지금부터 붙은 이자'].map(t => h('th', { scope: 'col' }, t)))), h('tbody', {}, ends.map(r => h('tr', {}, h('td', {}, `${r.ym.slice(0, 4)}년`), h('td', {}, won(r.total)), h('td', {}, won(Math.round(r.interest))))))))),
    h('section', {}, h('div', { class: 'head' }, h('h2', {}, '만기 순서'), h('p', {}, '다음에 어디에 넣을지 미리 정해 두세요.')),
      dues.length ? h('div', { class: 'rows' }, dues.map(a => h('button', { type: 'button', class: 'row', onclick: () => assetForm(a) }, h('b', {}, a.name), h('span', { class: 'num' }, won(a.amount)), h('span', { class: 'sub inline' }, h('span', {}, nameOf(a.owner)), h('span', {}, dueText(a)), a.rate != null && h('span', {}, `연 ${a.rate}%`))))) : h('p', { class: 'none' }, '만기가 있는 자산이 없어요.')),
    h('section', { class: 'wide' }, h('div', { class: 'head' }, h('h2', {}, '이렇게 계산했어요'), btn('가정 바꾸기', assumeForm)),
      h('ul', { class: 'key' },
        h('li', {}, '매달 저축', h('span', { class: 'num' }, won(put))),
        o.short > 0 && h('li', {}, '매달 모자라서 꺼내 쓰는 돈', h('span', { class: 'num minus' }, won(-o.short))),
        h('li', {}, '주식·ISA·연금 연 수익률', h('span', { class: 'num' }, `${as.stock}%`)),
        h('li', {}, '만기 뒤 다시 넣을 금리', h('span', { class: 'num' }, `연 ${as.reinvest}%`)),
        h('li', {}, '이자에서 떼는 세금', h('span', { class: 'num' }, `${as.tax}%`))),
      h('p', { class: 'help', css: 'margin-top:8px;max-width:46em' }, '다음 달부터 매달 1일에 기본값의 저축이 들어간다고 보고 계산해요. 금리를 안 적은 돈은 늘지 않는 걸로, 저축은 만기 뒤에도 같은 금액으로 이어지는 걸로 봐요. 온투업은 원금 손실, 달러 자산은 환율에 따라 실제와 달라질 수 있어요. 남는 돈과 총액에서 뺀 돈은 넣지 않았어요.')))];
}
function goalForm(g) {
  const v = g || { name: '', amount: '' };
  form({
    title: g ? '목표 고치기' : '목표 추가',
    body: [text('name', '이름', v.name, { required: true, placeholder: '예: 이사 자금' }), money('amount', '모을 금액(만원)', v), text('by', '언제까지(안 정했으면 비워요)', v.by || '', { type: 'month', placeholder: '2029-12' })],
    save(f) {
      if (f.by && (!/^\d{4}-(0[1-9]|1[0-2])$/.test(f.by) || f.by <= thisYm())) throw ['by', '다음 달 이후로 2029-12처럼 적어 주세요.'];
      change([{ col: 'goals', id: g?.id || uid(), data: { name: f.name.trim(), amount: readMoney(f.amount), by: f.by || null } }], `${f.name.trim()} 저장했어요`);
    },
    remove: g && (() => change([{ col: 'goals', id: g.id, data: null }], `${g.name} 지웠어요`)),
  });
}
function assumeForm() {
  const a = assume(), pct = (n, t, help) => h('div', {}, text(n, t, a[n], { inputmode: 'decimal' }), h('p', { class: 'help' }, help));
  form({
    title: '가정 바꾸기',
    body: [pct('stock', '주식·ISA·연금 연 수익률(%)', '0이면 지금 금액 그대로 둬요. 떨어질 때를 보려면 −5처럼 적어요.'), pct('reinvest', '만기 뒤 다시 넣을 금리(연 %)', '만기 뒤의 돈과 연결 안 한 저축에 붙는 금리예요.'), pct('tax', '이자에서 떼는 세금(%)', '일반 예금과 채권은 15.4%예요.')],
    save(f) {
      const next = {};
      for (const k of ['stock', 'reinvest', 'tax']) { next[k] = Number(String(f[k]).replace(/[−–]/g, '-').replace('%', '')); if (f[k] === '' || !(next[k] >= (k === 'stock' ? -50 : 0) && next[k] <= 50)) throw [k, '숫자로 적어 주세요.']; }
      change([{ col: 'settings', id: 'settings', data: { ...strip(state.settings), assume: next } }], '다시 계산했어요');
    },
  });
}

// 설정 -------------------------------------------------------------------------
function settingsForm() {
  const box = form({
    title: '설정', saveText: '이름 저장',
    body: [
      members().map((m, i) => text(m.id, `${i + 1}번째 사람 이름`, m.name, { required: true })),
      h('div', { class: 'field' }, h('b', {}, '자료 보관'), h('p', { class: 'help' }, '한 달에 한 번쯤 내려받아 두면 안심이에요. 금액이 그대로 들어 있으니 보관에 주의하세요.'),
        h('div', { class: 'btns' }, btn('백업 파일 저장', () => download(`home-asset-${today()}.json`, JSON.stringify(toFile(state), null, 1), 'application/json')), btn('엑셀용 저장', () => download(`home-asset-${today()}.csv`, csv(), 'text/csv')), btn('백업 불러오기', () => { box.close(); openFile(); }))),
      user && h('div', { class: 'field' }, h('b', {}, '로그인'), h('p', { class: 'help' }, user.email), h('div', { class: 'btns' }, btn('로그아웃', () => { box.close(); gate.leave(); })))],
    save(f) { change([{ col: 'settings', id: 'settings', data: { ...strip(state.settings), members: members().map(m => ({ ...m, name: f[m.id].trim() })) } }], '이름을 바꿨어요'); },
  });
}
function csv() {
  const q = v => { let t = String(v ?? ''); if (/^[=+\-@]/.test(t) && !Number.isFinite(+t)) t = "'" + t; return `"${t.replace(/"/g, '""')}"`; };
  const lines = [['구분', '이름', '종류', '금액(만원)', '금리(%)', '만기일', '메모', '총액 포함'], ...assets().map(a => [nameOf(a.owner), a.name, C.kindOf(a.kind).name, C.signed(a), a.rate, a.due, a.memo, a.excluded ? '아니요' : '예']), [], ['달', '들어온 돈', '주거비', '지출', '저축', '남은 돈'], ...Object.entries(state.months).sort().map(([k, m]) => { const f = C.flow(m.items); return [k, f.in, f.home, f.out, f.save, f.left]; }), [], ['달', '총자산(만원)'], ...Object.entries(state.snapshots).sort().map(([k, s]) => [k, s.total])];
  return '\ufeff' + lines.map(l => l.map(q).join(',')).join('\r\n');
}
function download(name, body, type) {
  const a = h('a', { href: URL.createObjectURL(new Blob([body], { type })), download: name });
  document.body.append(a); a.click(); a.remove(); setTimeout(() => URL.revokeObjectURL(a.href), 1000);
}
function openFile() {
  const input = h('input', { type: 'file', accept: '.json,application/json', onchange: async () => {
    let data, bad;
    try { data = JSON.parse(await input.files[0].text()); bad = checkFile(data); } catch { bad = '파일을 읽지 못했어요. .json 파일이 맞는지 확인해 주세요.'; }
    if (bad) return toast(bad);
    const put = () => {
      const keep = new Set(toOps(data).map(o => o.col + '/' + o.id)), gone = [];
      for (const col of ['assets', 'plan', 'goals', 'months', 'snapshots']) for (const id of Object.keys(state[col])) if (!keep.has(col + '/' + id)) gone.push({ col, id, data: null });
      const ops = [...gone, ...toOps(data)], had = !!state.settings, back = had && inverse(state, ops);
      filled = ''; ui.picked = false; send(ops);
      toast(`자산 ${data.assets.length}개를 불러왔어요`, had && (() => { send(back); toast('되돌렸어요'); }));
    };
    if (!state.settings) return put();
    form({ title: '백업 불러오기', saveText: '불러오기', body: [h('p', {}, `자산 ${data.assets.length}개, 매달 기본값 ${data.plan.length}개가 들어 있어요. 지금 자료는 모두 이 파일 내용으로 바뀌어요.`)], save: put });
  } });
  input.click();
}
function first() {
  if (state.seed) {
    let data; try { data = JSON.parse(state.seed); } catch { /* 깨진 자료는 건너뛰고 직접 고르게 한다 */ }
    if (data && !checkFile(data)) { ui.picked = false; screen(h('p', {}, '자료를 넣고 있어요. 잠깐만 기다려 주세요.')); send(toOps(data)); return; }
  }
  root.replaceChildren(h('div', { class: 'gate' }, h('div', {}, h('h1', {}, '자료를 넣어 볼까요'), h('p', {}, '받아 둔 자료 파일을 고르면 엑셀 내용이 그대로 들어가요.'),
    h('button', { type: 'button', class: 'btn full', onclick: openFile }, '자료 파일 고르기'), btn('빈 상태로 시작하기', () => send([{ col: 'settings', id: 'settings', data: SETTINGS }])), h('button', { type: 'button', class: 'btn quiet', onclick: () => gate?.leave() }, '로그아웃'))));
}

// 입력 창 ------------------------------------------------------------------------
const text = (name, label, value, attrs = {}) => h('label', {}, h('span', {}, label), h('input', { name, value: value ?? '', type: 'text', autocomplete: 'off', maxlength: 120, ...attrs }));
const pick = (name, label, options, value) => h('label', {}, h('span', {}, label), h('select', { name }, options.map(([v, t]) => h('option', { value: v, selected: v === value }, t))));
const check = (name, label, on) => h('label', { class: 'check' }, h('input', { type: 'checkbox', name, checked: on }), h('span', {}, label));
const radios = (name, label, options, value) => h('fieldset', { class: 'field' }, h('legend', {}, label), h('div', { class: 'choices' }, options.map(([v, t]) => h('label', { class: 'check' }, h('input', { type: 'radio', name, value: v, checked: v === value }), h('span', {}, t)))));
function money(name, label, v) {
  const out = h('p', { class: 'help', 'aria-live': 'polite' });
  const show = () => { const n = C.evalAmount(input.value); out.textContent = n == null ? '엑셀처럼 100+20-5 라고 적어도 계산해 드려요.' : man(n) + '원'; };
  const input = h('input', { name, value: v.formula || (v.amount ?? ''), type: 'text', inputmode: 'decimal', autocomplete: 'off', required: true, oninput: show });
  const op = (sign, say) => h('button', { type: 'button', 'aria-label': say, onclick: () => { input.value = input.value.replace(/[+\-\s]+$/, '') + sign; input.focus(); show(); } }, sign === '-' ? '−' : sign);
  show();
  return h('div', {}, h('label', {}, h('span', {}, label), h('div', { class: 'money' }, input, op('+', '더하기'), op('-', '빼기'))), out);
}
function readMoney(t) {
  const n = C.evalAmount(t);
  if (n == null) throw ['amount', '금액은 숫자로 적어 주세요. 예: 500 또는 500-120'];
  if (n < 0 || n > 1e8) throw ['amount', n < 0 ? '금액은 0보다 커야 해요. 빚은 종류를 "대출"로 골라 주세요.' : '금액은 만원 단위로 적어 주세요.'];
  return n;
}
function form({ title, body, save, remove, saveText = '저장', seen }) {
  const err = h('p', { class: 'err', role: 'alert' });
  const read = () => { const f = {}; for (const e of el.elements) if (e.name) { if (e.type === 'radio') { if (e.checked) f[e.name] = e.value; } else f[e.name] = e.type === 'checkbox' ? e.checked : e.value; } return f; };
  const el = h('form', { method: 'dialog', novalidate: true, onsubmit: e => {
    e.preventDefault(); err.textContent = '';
    try {
      const empty = [...el.elements].find(x => x.required && !x.value.trim());
      if (empty) throw [empty.name, `${empty.closest('label').querySelector('span').textContent} 칸을 채워 주세요.`];
      save(read()); box.close();
    } catch (x) { if (!Array.isArray(x)) throw x; err.textContent = x[1]; el.elements[x[0]]?.focus(); }
  } }, h('h2', { tabindex: -1 }, title), body, err,
    seen?.at && h('p', { class: 'help' }, `마지막 수정: ${new Date(seen.at).toLocaleDateString('ko-KR')}${seen.by ? `, ${seen.by}` : ''}`),
    h('div', { class: 'foot' }, remove && btn('지우기', () => { box.close(); remove(read()); }, 'bad'), btn('닫기', () => box.close()), h('button', { class: 'btn full' }, saveText)));
  const box = h('dialog', { 'aria-label': title, onclose: () => box.remove(), onclick: e => { if (e.target === box) box.close(); } }, el);
  box.read = read;
  document.body.append(box); box.showModal();
  const firstEmpty = el.querySelector('input[type=text]');
  (firstEmpty && !firstEmpty.value ? firstEmpty : el.querySelector('h2')).focus();
  return box;
}

// 로그인 화면 -----------------------------------------------------------------------
function screen(...kids) { root.replaceChildren(h('div', { class: 'gate' }, h('div', {}, h('h1', {}, '우리집 자산'), ...kids))); }
function busy(f, on) { for (const e of f.elements) e.disabled = on; }
function login(message) {
  const err = h('p', { class: 'err', role: 'alert' }, message || '');
  const mail = text('email', '이메일', gate.lastEmail(), { type: 'email', autocomplete: 'email', inputmode: 'email', required: true });
  const f = h('form', { novalidate: true, onsubmit: async e => {
    e.preventDefault(); err.textContent = '';
    const email = f.elements.email.value.trim().toLowerCase();
    if (!/^\S+@\S+\.\S+$/.test(email)) { err.textContent = '이메일 주소를 다시 확인해 주세요.'; return; }
    busy(f, true);
    try { await gate.send(email); sent(email); } catch (x) { err.textContent = reason(x); busy(f, false); }
  } }, mail, h('button', { class: 'btn full' }, '로그인 메일 받기'), err);
  screen(h('p', {}, '등록한 이메일로 받은 링크를 눌러야 들어올 수 있어요. 비밀번호는 없어요.'), f);
  return f;
}
function sent(email) {
  const err = h('p', { class: 'err', role: 'alert' });
  const f = h('form', { novalidate: true, onsubmit: e => {
    e.preventDefault(); const url = f.elements.url.value.trim();
    if (!gate.isLink(url)) { err.textContent = '로그인 메일의 링크가 아니에요. 메일의 파란 글씨를 길게 눌러 복사해 주세요.'; return; }
    err.textContent = ''; busy(f, true);
    gate.enter(email, url).catch(x => { err.textContent = reason(x); busy(f, false); });
  } }, text('url', '메일의 링크 붙여 넣기', '', { type: 'url', maxlength: 4000 }), h('button', { class: 'btn quiet' }, '이 링크로 들어가기'), err);
  screen(h('p', {}, `${email} 주소로 메일을 보냈어요. 메일을 열고 링크를 누르면 바로 들어와요. 몇 분이 지나도 안 보이면 스팸함을 확인해 주세요.`), h('hr'), h('p', {}, '링크가 다른 앱에서 열린다면, 링크를 길게 눌러 복사해서 여기에 넣어 주세요.'), f, btn('다른 이메일로 받기', () => login()));
}
async function arrive(url) {
  const clean = () => history.replaceState(null, '', location.pathname);
  const email = gate.lastEmail();
  if (email) {
    screen(h('p', {}, '들어가는 중이에요.'));
    try { await gate.enter(email, url); clean(); return; } catch (x) { if (x?.code !== 'auth/invalid-email') { clean(); login(reason(x)); return; } }
  }
  const f = login('메일을 받은 주소를 한 번 더 적어 주세요.');
  f.querySelector('.btn').textContent = '들어가기';
  f.addEventListener('submit', async e => {
    e.preventDefault(); e.stopImmediatePropagation(); busy(f, true);
    try { await gate.enter(f.elements.email.value.trim().toLowerCase(), url); clean(); } catch (x) { clean(); login(reason(x)); }
  }, { capture: true });
}

let off;
let fillTimer, asked = false;
function askSetup() { if (asked || !state.settings || !needSetup() || document.querySelector('dialog')) return; asked = true; setupForm(); }
const show = s => {
  state = s;
  if (!s.ready) return;
  // 그리다가 문제가 생기면 멈춰 있지 말고 알려 준다
  try { draw(); } catch (e) { console.error(e); screen(h('p', {}, '화면을 여는 중에 문제가 생겼어요. 새로고침해 주세요.'), btn('새로고침', () => location.reload(), 'full')); return; }
  // 여러 묶음이 나눠서 들어오므로 다 들어온 뒤에 이번 달 기록을 만든다
  clearTimeout(fillTimer);
  fillTimer = setTimeout(() => { if (!state?.ready) return; monthly(); if (!preview) askSetup(); }, preview ? 0 : 600);
};
export async function start(config, hook) {
  if (preview) { store = memoryStore(preview); store.subscribe(show); return; }
  if (window.top !== window.self) { root.replaceChildren(); return; }
  try { gate = await connect(config, hook); } catch { screen(h('p', {}, '연결하지 못했어요. 새로고침해 주세요.')); return; }
  if (!gate) { screen(h('p', {}, '아직 준비 중이에요. 이메일 인증을 연결하면 열려요.')); return; }
  let message = '';
  gate.watch((u, expired) => {
    if (expired) message = '24시간 동안 쓰지 않아서 로그아웃됐어요. 메일로 다시 들어와 주세요.';
    off?.(); off = null; user = u; state = null; filled = '';
    document.querySelectorAll('dialog').forEach(d => d.close());
    if (!u) { if (gate.isLink(location.href)) arrive(location.href); else login(message); message = ''; return; }
    if (gate.isLink(location.href)) history.replaceState(null, '', location.pathname);
    screen(h('p', {}, '자료를 불러오는 중이에요.'));
    const slow = setTimeout(() => { if (!state) screen(h('p', {}, '자료를 아직 못 받았어요. 인터넷 연결을 확인하고 새로고침해 주세요.')); }, 15000);
    store = gate.store(u);
    off = store.subscribe(s => { clearTimeout(slow); show(s); }, e => {
      clearTimeout(slow);
      message = e?.code === 'permission-denied' ? '이 이메일로는 들어올 수 없어요. 등록한 이메일인지 확인해 주세요.' : '자료를 불러오지 못했어요. 잠시 뒤에 다시 들어와 주세요.';
      gate.leave();
    });
  });
}
addEventListener('offline', () => state && toast('인터넷이 끊겼어요. 연결될 때까지 창을 닫지 마세요.'));
if (!globalThis.HOME_ASSET_MANUAL) start();
