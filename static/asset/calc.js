// 계산만 하는 파일. 금액 단위는 모두 만원이에요.

export const KINDS = [
  { id: 'stock', name: '주식', growth: true },
  { id: 'isa', name: 'ISA', growth: true },
  { id: 'pension', name: '연금', growth: true },
  { id: 'bond', name: '채권' },
  { id: 'saving', name: '예금·적금' },
  { id: 'note', name: '발행어음' },
  { id: 'cash', name: '파킹·현금' },
  { id: 'p2p', name: '온투업' },
  { id: 'house', name: '부동산·보증금' },
  { id: 'debt', name: '대출', debt: true },
  { id: 'etc', name: '기타' },
];
export const kindOf = id => KINDS.find(k => k.id === id) || KINDS[KINDS.length - 1];
export const DEFAULT_ASSUME = { reinvest: 3, stock: 0, tax: 15.4 };

// "=100+20+3" 같은 엑셀식 덧셈·뺄셈을 그대로 받는다. 알 수 없는 글자가 있으면 null
export function evalAmount(text) {
  const t = String(text ?? '').replace(/^\s*=/, '').replace(/[,\s]/g, '').replace(/[−–－]/g, '-').replace(/＋/g, '+');
  if (!/^[+-]?\d+(\.\d+)?([+-]\d+(\.\d+)?)*$/.test(t)) return null;
  const sum = t.match(/[+-]?\d+(\.\d+)?/g).reduce((a, n) => a + Number(n), 0);
  return Math.round(sum * 10000) / 10000;
}
export const isFormula = text => /\d\s*[+\-−–－＋]\s*\d/.test(String(text ?? ''));

const comma = n => n.toLocaleString('ko-KR', { maximumFractionDigits: 1 });
// 12345 → "1억 2,345만"
export function man(n) {
  const sign = n < 0 ? '−' : '';
  let a = Math.abs(n);
  if (a >= 1000) a = Math.round(a);
  if (a < 10000) return sign + comma(Math.round(a * 10) / 10) + '만';
  const r = Math.round(a), eok = Math.floor(r / 10000), rest = r % 10000;
  return `${sign}${comma(eok)}억${rest ? ' ' + comma(rest) + '만' : ''}`;
}

// 날짜 ----------------------------------------------------------------
export const ymOf = d => `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}`;
export const isoOf = d => `${ymOf(d)}-${String(d.getDate()).padStart(2, '0')}`;
export function addMonths(ym, n) {
  const [y, m] = ym.split('-').map(Number), t = y * 12 + m - 1 + n;
  return `${Math.floor(t / 12)}-${String(t % 12 + 1).padStart(2, '0')}`;
}
export function monthsBetween(a, b) {
  const [y1, m1] = a.split('-').map(Number), [y2, m2] = b.split('-').map(Number);
  return (y2 - y1) * 12 + m2 - m1;
}
export const ymText = ym => { const [y, m] = ym.split('-').map(Number); return `${y}년 ${m}월`; };
export const dayText = iso => { const [y, m, d] = iso.split('-').map(Number); return `${y}.${m}.${d}`; };
const utc = iso => { const [y, m, d] = iso.split('-').map(Number); return Date.UTC(y, m - 1, d); };
export const daysUntil = (iso, todayIso) => Math.round((utc(iso) - utc(todayIso)) / 864e5);

// 합계 ----------------------------------------------------------------
export const signed = a => (kindOf(a.kind).debt ? -1 : 1) * a.amount;
export const counted = assets => assets.filter(a => !a.excluded);
export const totalOf = assets => counted(assets).reduce((s, a) => s + signed(a), 0);
export function byOwner(assets, members) {
  const ids = [...members.map(m => m.id), 'etc'];
  const out = Object.fromEntries(ids.map(i => [i, 0]));
  for (const a of counted(assets)) out[ids.includes(a.owner) ? a.owner : 'etc'] += signed(a);
  return out;
}
// 들어온 돈(in), 주거비(home), 지출(out), 저축(save). 주거비로 정한 적이 없는 예전 항목은 이름을 보고 나눈다
export const sideOf = i => i.kind === 'out' && !i.set && /이자|월세|전세/.test(i.name) ? 'home' : i.kind;
export function flow(items) {
  const s = { in: 0, home: 0, out: 0, save: 0 };
  for (const i of items) s[sideOf(i)] += i.amount;
  return { ...s, left: s.in - s.home - s.out - s.save, rate: s.in ? s.save / s.in : 0 };
}

// 매달 1일: 그 달 저축을 자산에 더한다 ------------------------------------------
// 이 달부터 저절로 더한다. 그 전 달 저축은 처음 적은 금액에 이미 들어 있다고 본다
export const AUTO_FROM = '2027-02';
const round = n => Math.round(n * 1e4) / 1e4;
// assets: 읽어 온 자산 { id: 내용 또는 null }. 만기가 있는 달부터는 더 넣지 않고, 연결된 적 없는 저축은 자산을 새로 만든다
export const saveTarget = i => i.asset || 'save-' + i.id;
export function applyMonth(ym, items, assets, members) {
  const next = {}, applied = {}, links = {};
  items.filter(i => i.kind === 'save' && i.amount > 0).forEach((i, k) => {
    const id = saveTarget(i);
    let a = next[id] || assets[id];
    if (!a) {
      if (i.asset) return;
      a = { owner: members.find(m => i.name.includes(m.name))?.id || 'etc', name: i.name, kind: 'saving', amount: 0, rate: null, due: null, memo: '', taxFree: /미래적금|도약/.test(i.name), excluded: false, order: Date.now() + k };
    }
    if (a.due && a.due.slice(0, 7) <= ym) return;
    if (!i.asset) links[i.id] = id;
    next[id] = { ...a, amount: round(a.amount + i.amount), formula: null };
    applied[id] = round((applied[id] || 0) + i.amount);
  });
  return { assets: next, applied, links, items: items.map(i => links[i.id] ? { ...i, asset: links[i.id] } : i) };
}

// 앞으로 계산 -----------------------------------------------------------
// 한 칸은 한 달. 다음 달부터 저축이 들어가고, 이자는 세금을 뺀 만큼만 붙는다.
// 만기가 있는 돈은 단리로 쌓였다가 만기에 원금과 이자를 합쳐 재예치 금리로 옮긴다.
// 만기 없는 돈은 매달 이자가 원금에 더해진다.
// short: 매달 모자라는 돈. 갖고 있는 돈에서 꺼내 쓴다고 본다.
export function project({ assets, saves, assume, todayIso, months, extra = 0, short = 0 }) {
  const a = { ...DEFAULT_ASSUME, ...assume };
  const keep = 1 - a.tax / 100, start = todayIso.slice(0, 7);
  let pool = 0, debt = 0;
  const boxes = new Map();
  for (const x of counted(assets)) {
    const k = kindOf(x.kind);
    if (k.debt) { debt += x.amount; continue; }
    const end = x.due ? Math.round(daysUntil(x.due, todayIso) / 30.4375) : Infinity;
    if (end <= 0) { pool += x.amount; continue; }
    const r = k.growth ? (x.rate ?? a.stock) / 1200 : (x.rate ?? 0) / 1200 * (x.taxFree ? 1 : keep);
    boxes.set(x.id, { p: x.amount, acc: 0, r, end });
  }
  const now = totalOf(assets);
  const rows = [{ m: 0, ym: start, total: now, put: 0, interest: 0 }];
  let put = 0, interest = 0;
  for (let m = 1; m <= months; m++) {
    for (const b of boxes.values()) {
      const i = b.p * b.r;
      interest += i;
      if (b.end === Infinity) b.p += i; else b.acc += i;
    }
    const pi = Math.max(0, pool) * a.reinvest / 1200 * keep;
    pool += pi; interest += pi;
    for (const s of saves) {
      const b = s.asset && boxes.get(s.asset);
      if (b) b.p += s.amount; else pool += s.amount;
      put += s.amount;
    }
    pool += extra - short; put += extra - short;
    for (const [id, b] of boxes) if (m >= b.end) { pool += b.p + b.acc; boxes.delete(id); }
    let total = pool - debt;
    for (const b of boxes.values()) total += b.p + b.acc;
    rows.push({ m, ym: addMonths(start, m), total, put, interest });
  }
  return rows;
}

const MAX = 600;
// 목표 금액에 처음 닿는 달. 50년 안에 못 닿으면 null
export function reach(opts, goal) {
  const rows = project({ ...opts, months: MAX });
  return rows.find(r => r.total >= goal - 1e-6) || null;
}
// 정한 날까지 목표를 채우려면 매달 얼마를 더 모아야 하는지
export function extraFor(opts, goal, ym) {
  const months = monthsBetween(opts.todayIso.slice(0, 7), ym);
  if (months < 1) return null;
  const end = extra => project({ ...opts, months, extra }).at(-1).total;
  if (end(0) >= goal) return 0;
  // extra에 대해 직선으로 늘어나므로 두 점이면 충분하다
  const base = end(0), slope = end(1) - base;
  return (goal - base) / slope;
}

// 1년 동안 들어올 이자(세후). 지금 금액과 적어 둔 금리로만 센다.
export function yearInterest(assets, assume) {
  const keep = 1 - ({ ...DEFAULT_ASSUME, ...assume }).tax / 100;
  return counted(assets).filter(a => !kindOf(a.kind).growth && !kindOf(a.kind).debt && a.rate)
    .reduce((s, a) => s + a.amount * a.rate / 100 * (a.taxFree ? 1 : keep), 0);
}

// 챙길 것 ---------------------------------------------------------------
export function todos({ assets, plan, todayIso, setup }) {
  const out = [], left = flow(plan).left;
  if (setup) out.push({ id: 'setup', level: 2, type: 'setup', title: '한 번만 확인해 주세요', body: '미래적금, 주거비, ISA를 누르면 한 번에 정리할 수 있어요.' });
  if (left < 0) out.push({ id: 'short', level: 2, type: 'month', amount: -left, title: '매달 돈이 모자라요', body: '들어오는 돈보다 쓰고 모으는 돈이 많아요. 월급·저축의 금액을 확인해 주세요.' });
  for (const a of assets.filter(x => x.due)) {
    const d = daysUntil(a.due, todayIso);
    if (d < 0) out.push({ id: 'due-' + a.id, level: 2, type: 'asset', target: a.id, title: `${a.name} 만기가 지났어요`, body: `${dayText(a.due)} 만기였어요. 옮긴 곳과 금액으로 바꿔 주세요.` });
    else if (d <= 60) out.push({ id: 'due-' + a.id, level: 2, type: 'asset', target: a.id, title: `${a.name} 만기가 ${d ? d + '일 남았어요' : '오늘이에요'}`, body: `${dayText(a.due)}에 끝나요. 다음에 어디에 넣을지 정해 두면 쉬는 날이 없어요.` });
  }
  for (const s of plan.filter(i => i.kind === 'save' && !assets.some(a => a.id === i.asset)))
    out.push({ id: 'link-' + s.id, level: 1, type: 'link', target: s.id, title: `${s.name} 잔액이 자산 목록에 없어요`, body: '지금까지 모은 금액이 있으면 적어 주세요. 안 적으면 다음 달 1일부터 0원에서 쌓여요.' });
  const idle = counted(assets).filter(a => ['cash', 'saving', 'note', 'bond'].includes(a.kind) && !a.rate);
  const sum = idle.reduce((s, a) => s + a.amount, 0);
  if (sum >= 100) out.push({ id: 'idle', level: 1, type: 'asset', target: idle.sort((a, b) => b.amount - a.amount)[0].id, amount: sum, title: '금리를 안 적은 돈이 있어요', body: `${idle.map(a => a.name).join(', ')}에 금리를 적으면 예상 금액이 더 정확해져요.` });
  const loan = plan.find(i => (i.kind === 'out' || i.kind === 'home') && /이자|대출/.test(i.name));
  if (loan && !assets.some(a => kindOf(a.kind).debt)) out.push({ id: 'debt', level: 1, type: 'debt', title: '이자는 나가는데 대출이 목록에 없어요', body: '남은 대출을 적으면 빚을 뺀 진짜 재산을 볼 수 있어요.' });
  return out.sort((a, b) => b.level - a.level);
}
