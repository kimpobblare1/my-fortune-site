// 자료 보관함. 화면은 state만 보고, 바꿀 때는 commit만 부른다.
// commit([{ col:'assets', id:'x', data:{...} }, { col:'assets', id:'y', data:null }])  null이면 삭제

export const COLS = ['assets', 'plan', 'months', 'snapshots', 'goals'];
export const SETTINGS = { members: [{ id: 'm1', name: '나' }, { id: 'm2', name: '배우자' }], assume: { reinvest: 3, stock: 0, tax: 15.4 } };
const blank = () => ({ ready: false, settings: null, assets: {}, plan: {}, months: {}, snapshots: {}, goals: {} });

import { applyMonth, saveTarget } from './calc.js?v=20270103-3';

// 되돌리기용: 바꾸기 전 모습
export const inverse = (state, ops) => ops.map(({ col, id }) => ({ col, id, data: col === 'settings' ? state.settings : state[col][id] ?? null })).reverse();

export function memoryStore(seed) {
  let state = { ...blank(), ready: true }, listen = () => {};
  const store = {
    get state() { return state; },
    subscribe(fn) { listen = fn; fn(state); return () => {}; },
    async commit(ops) {
      const next = { ...state };
      for (const { col, id, data } of ops) {
        if (col === 'settings') { next.settings = data; continue; }
        next[col] = { ...next[col] };
        if (data) next[col][id] = structuredClone(data); else delete next[col][id];
      }
      state = next; listen(state);
    },
    async addSaves(ym, members) {
      const m = state.months[ym];
      if (!m || m.applied) return null;
      const r = applyMonth(ym, m.items, state.assets, members);
      await store.commit([...Object.entries(r.assets).map(([id, data]) => ({ col: 'assets', id, data })), ...Object.entries(r.links).filter(([id]) => state.plan[id]).map(([id, asset]) => ({ col: 'plan', id, data: { ...state.plan[id], asset } })), { col: 'months', id: ym, data: { ...m, items: r.items, applied: r.applied, skip: null } }]);
      return r;
    },
  };
  if (seed) store.commit(toOps(seed));
  return store;
}

export function fireStore(fb, db, who) {
  let state = blank();
  const home = fb.doc(db, 'homes', 'home');
  return {
    get state() { return state; },
    subscribe(fn, fail) {
      // 인터넷이 끊기면 파이어베이스가 '비어 있음'을 먼저 알려 준다. 서버가 확인해 준 자료를 한 번 받기 전에는 믿지 않는다
      const seen = new Set();
      const got = (key, patch) => { seen.add(key); state = { ...state, ...patch, ready: seen.size === COLS.length + 1 }; if (state.ready) fn(state); };
      const wait = { includeMetadataChanges: true };
      const early = (key, s) => !seen.has(key) && s.metadata.fromCache;
      const offs = [fb.onSnapshot(home, wait, s => {
        if (early('settings', s)) return;
        // seed: 데이터베이스에 미리 넣어 둔 첫 자료. 설정을 저장하면 그 자리를 덮어써서 저절로 사라진다
        const data = s.exists() ? s.data() : null, settings = data?.members ? data : null;
        if (!seen.has('settings') || JSON.stringify(settings) !== JSON.stringify(state.settings)) got('settings', { settings, seed: settings ? null : data?.seed });
      }, fail)];
      for (const col of COLS) offs.push(fb.onSnapshot(fb.collection(home, col), wait, s => {
        if (early(col, s) || (seen.has(col) && !s.docChanges().length)) return;
        got(col, { [col]: Object.fromEntries(s.docs.map(d => [d.id, d.data()])) });
      }, fail));
      return () => offs.forEach(f => f());
    },
    async commit(ops) {
      // 한 번에 500개까지만 묶을 수 있어서 나눠 보낸다
      for (let i = 0; i < ops.length; i += 400) {
        const b = fb.writeBatch(db);
        for (const { col, id, data } of ops.slice(i, i + 400)) {
          const ref = col === 'settings' ? home : fb.doc(home, col, id);
          if (data) b.set(ref, JSON.parse(JSON.stringify({ ...data, by: who, at: Date.now() }))); else b.delete(ref);
        }
        await b.commit();
      }
    },
    // 그 달 저축을 자산에 더한다. 서버에서 '아직 안 더했는지'를 확인하고 한 번에 쓰기 때문에, 둘이 동시에 열어도 한 번만 더해진다
    addSaves: (ym, members) => fb.runTransaction(db, async t => {
      const month = fb.doc(home, 'months', ym), got = await t.get(month);
      if (!got.exists() || got.data().applied) return null;
      const m = got.data(), saves = m.items.filter(i => i.kind === 'save'), assets = {}, plans = {};
      for (const id of new Set(saves.map(saveTarget))) { const s = await t.get(fb.doc(home, 'assets', id)); assets[id] = s.exists() ? s.data() : null; }
      for (const i of saves) if (!i.asset) { const s = await t.get(fb.doc(home, 'plan', i.id)); plans[i.id] = s.exists() ? s.data() : null; }
      const r = applyMonth(ym, m.items, assets, members), stamp = { by: who, at: Date.now() };
      for (const [id, a] of Object.entries(r.assets)) t.set(fb.doc(home, 'assets', id), { ...a, ...stamp });
      for (const [id, asset] of Object.entries(r.links)) if (plans[id]) t.set(fb.doc(home, 'plan', id), { ...plans[id], asset, ...stamp });
      t.set(month, { ...m, items: r.items, applied: r.applied, skip: null, ...stamp });
      return r;
    }),
  };
}

// 파일로 내려받고 불러오기 -------------------------------------------------
const clean = ({ by, at, ...x }) => x;
export function toFile(state) {
  const list = o => Object.entries(o).map(([id, v]) => ({ ...clean(v), id }));
  const map = o => Object.fromEntries(Object.entries(o).map(([id, v]) => [id, clean(v)]));
  return { type: 'home-asset', version: 1, savedAt: new Date().toISOString(), settings: clean(state.settings || SETTINGS), assets: list(state.assets), plan: list(state.plan), goals: list(state.goals), months: map(state.months), snapshots: map(state.snapshots) };
}
export function checkFile(f) {
  if (f?.type !== 'home-asset' || !Array.isArray(f.assets) || !Array.isArray(f.plan) || !f.settings?.members?.length) return '이 사이트에서 만든 자료 파일이 아니에요.';
  const bad = [...f.assets, ...f.plan].find(x => !x.id || typeof x.name !== 'string' || !Number.isFinite(x.amount));
  return bad ? `"${bad.name ?? '이름 없음'}"의 금액이나 이름이 잘못됐어요.` : null;
}
export function toOps(f) {
  const ops = [{ col: 'settings', id: 'settings', data: f.settings }];
  for (const col of ['assets', 'plan', 'goals']) for (const { id, ...data } of f[col] || []) ops.push({ col, id, data });
  for (const col of ['months', 'snapshots']) for (const [id, data] of Object.entries(f[col] || {})) ops.push({ col, id, data });
  return ops;
}
