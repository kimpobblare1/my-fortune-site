// 화면 조작만 맡는다. 운세와 번호 계산은 모두 Rust가 빌드할 때 끝낸다.
{
  const all = (s, el = document) => [...el.querySelectorAll(s)];
  const store = {
    get() { try { return localStorage.getItem('zodiac'); } catch { return null; } },
    set(v) { try { localStorage.setItem('zodiac', v); } catch { /* 저장이 막힌 브라우저 */ } },
  };

  // 눈에 보이게 천천히 내려간다. 브라우저의 부드러운 스크롤에 기대지 않고 직접 움직인다.
  let trip = 0;
  const glide = (el, done) => {
    const id = ++trip;
    const from = scrollY;
    const goal = () => Math.min(el.getBoundingClientRect().top + scrollY - 16, document.documentElement.scrollHeight - innerHeight);
    const jump = (y) => scrollTo({ top: y, behavior: 'instant' });
    if (matchMedia('(prefers-reduced-motion: reduce)').matches) { jump(goal()); done(); return; }
    let start;
    const step = (now) => {
      if (id !== trip) return;
      start ??= now;
      const t = Math.min(1, (now - start) / 700);
      jump(from + (goal() - from) * (t < 0.5 ? 4 * t ** 3 : 1 - (2 - 2 * t) ** 3 / 2));
      if (t < 1) requestAnimationFrame(step); else done();
    };
    requestAnimationFrame(step);
  };
  for (const stop of ['touchstart', 'wheel']) addEventListener(stop, () => { trip += 1; }, { passive: true });

  // 띠 고르기: 고른 띠의 풀이와 번호만 보여 준다
  const slugs = all('[data-z]').map((e) => e.dataset.z);
  const choose = (slug) => {
    all('[data-z]').forEach((e) => e.classList.toggle('on', e.dataset.z === slug));
    all('[data-row]').forEach((e) => e.classList.toggle('on', e.dataset.row === slug));
    all('.picker [data-pick]').forEach((e) => e.setAttribute('aria-pressed', e.dataset.pick === slug));
  };
  if (slugs.length) {
    const saved = store.get();
    const asked = location.hash.slice(1); // 신년운세에서 index.html#rat 처럼 넘어온 경우
    if (slugs.includes(asked)) {
      choose(asked);
      store.set(asked);
      document.getElementById(asked)?.scrollIntoView({ block: 'start', behavior: 'instant' });
    } else {
      choose(slugs.includes(saved) ? saved : slugs[0]);
    }
    all('[data-pick]').forEach((b) => b.addEventListener('click', () => {
      choose(b.dataset.pick);
      store.set(b.dataset.pick);
      // 바뀐 풀이로 화면을 옮기고, 제목을 잠깐 칠해 바뀐 곳을 알린다
      const panel = document.querySelector('.read.on');
      const title = panel.querySelector('h2');
      panel.classList.remove('fresh');
      glide(panel, () => {
        title.focus({ preventScroll: true });
        panel.classList.add('fresh');
      });
    }));
    all('[data-back]').forEach((b) => b.addEventListener('click', () => {
      glide(document.querySelector('.ask'), () => {
        document.querySelector('.picker [aria-pressed=true]').focus({ preventScroll: true });
      });
    }));
  }

  // 운 좋은 띠: 기간 고르기
  const tabs = all('[data-tab]');
  tabs.forEach((b) => b.addEventListener('click', () => {
    tabs.forEach((x) => x.setAttribute('aria-pressed', x === b));
    all('[data-tab-panel]').forEach((p) => { p.hidden = p.dataset.tabPanel !== b.dataset.tab; });
  }));

  // 일력 넘기기
  const pad = document.getElementById('pad');
  if (pad) {
    const leaves = all('.leaf', pad);
    const [prev, next] = [document.getElementById('prev'), document.getElementById('next')];
    const today = new Date(Date.now() + 9 * 3600e3).toISOString().slice(0, 10); // 한국 날짜
    let at = leaves.findIndex((l) => l.dataset.date === today);
    if (at < 0) at = Math.max(0, leaves.findIndex((l) => l.classList.contains('on')));
    const show = () => {
      leaves.forEach((l, i) => l.classList.toggle('on', i === at));
      prev.disabled = at === 0;
      next.disabled = at === leaves.length - 1;
    };
    next.addEventListener('click', () => {
      const torn = leaves[at].cloneNode(true);
      torn.classList.replace('on', 'torn');
      torn.setAttribute('aria-hidden', 'true');
      leaves[at].parentNode.append(torn);
      setTimeout(() => torn.remove(), 600);
      at += 1;
      show();
    });
    prev.addEventListener('click', () => { at -= 1; show(); });
    show();
  }

  const kst = new Date(Date.now() + 9 * 3600e3).toISOString().slice(0, 10);
  all('.stale').forEach((e) => { e.hidden = kst <= e.dataset.until; });

  // Rust(WebAssembly) 계산기는 필요할 때 한 번만 받는다
  let engine;
  const load = () => (engine ??= fetch(document.body.dataset.assets + 'saju.wasm')
    .then((r) => { if (!r.ok) throw new Error(r.status); return r.arrayBuffer(); })
    .then((b) => WebAssembly.instantiate(b))
    .then((m) => m.instance.exports)
    .catch((e) => { engine = undefined; throw e; }));
  const read = (x) => new TextDecoder().decode(new Uint8Array(x.memory.buffer, x.result_ptr(), x.result_len()));

  // 사주와 띠 찾기: 입력을 Rust(WebAssembly)에 넘기고 돌아온 결과를 보여 준다
  const form = document.querySelector('.birth');
  if (form) {
    const box = document.getElementById('result');
    const say = (text) => {
      const p = document.createElement('p');
      p.className = 'error';
      p.setAttribute('role', 'alert');
      p.textContent = text;
      box.replaceChildren(p);
    };
    const leap = form.querySelector('.leap');
    form.addEventListener('change', () => { leap.hidden = form.cal.value !== 'lunar'; });
    form.addEventListener('focusin', () => load().catch(() => {}), { once: true });
    form.addEventListener('submit', async (ev) => {
      ev.preventDefault();
      const [y, m, d] = ['y', 'm', 'd'].map((k) => Number(form.elements[k].value.replace(/\D/g, '')));
      if (!y || !m || !d) {
        say('태어난 해, 월, 일을 모두 적어 주세요.');
      } else if (y < 100) {
        say('태어난 해는 1967처럼 네 자리로 적어 주세요.');
      } else {
        try {
          const x = await load();
          const lunar = form.cal.value === 'lunar';
          const [ty, tm, td] = kst.split('-').map(Number);
          x.run(Number(form.dataset.kind), y, m, d, lunar, lunar && form.leap.checked, Number(form.hour?.value ?? -1), form.sex?.value === 'm', ty, tm, td);
          box.innerHTML = read(x);
        } catch {
          say('계산기를 불러오지 못했어요. 인터넷 연결을 확인하고 다시 눌러 주세요.');
        }
      }
      glide(box, () => box.focus({ preventScroll: true }));
    });
  }

  // 번호 조회: 공을 여섯 개 고르면 지난 회차와 맞춰 본다
  const grid = document.querySelector('.pick45');
  if (grid) {
    const box = document.getElementById('result');
    const go = document.getElementById('go');
    const said = document.getElementById('count');
    const cells = all('button', grid);
    let mine = [];
    let data;
    const show = () => {
      cells.forEach((c) => {
        const on = mine.includes(Number(c.value));
        c.setAttribute('aria-pressed', on);
        c.disabled = !on && mine.length === 6;
      });
      said.textContent = mine.length === 6 ? '여섯 개를 모두 골랐어요.' : `${6 - mine.length}개를 더 골라 주세요.`;
      go.disabled = mine.length !== 6;
    };
    const set = (n) => { mine = [...n]; box.replaceChildren(); show(); };
    const past = () => (data ??= fetch(document.body.dataset.assets + 'draws.csv')
      .then((r) => { if (!r.ok) throw new Error(r.status); return r.arrayBuffer(); })
      .catch((e) => { data = undefined; throw e; }));
    const run = async () => {
      try {
        const [x, d] = await Promise.all([load(), past()]);
        const at = x.data_ptr(d.byteLength);
        new Uint8Array(x.memory.buffer, at, d.byteLength).set(new Uint8Array(d));
        x.check(...mine);
        box.innerHTML = read(x);
      } catch {
        box.innerHTML = '<p class="error" role="alert">당첨번호를 불러오지 못했어요. 인터넷 연결을 확인하고 다시 눌러 주세요.</p>';
      }
      glide(box, () => box.focus({ preventScroll: true }));
    };
    grid.addEventListener('click', (ev) => {
      const c = ev.target.closest('button');
      if (!c) return;
      const n = Number(c.value);
      set(mine.includes(n) ? mine.filter((x) => x !== n) : [...mine, n]);
    });
    go.addEventListener('click', run);
    document.getElementById('clear').addEventListener('click', () => set([]));
    document.getElementById('random').addEventListener('click', () => {
      const bag = Array.from({ length: 45 }, (_, i) => i + 1);
      set(Array.from({ length: 6 }, () => bag.splice(Math.floor(Math.random() * bag.length), 1)[0]));
    });
    const zodiac = document.getElementById('fill');
    zodiac.addEventListener('change', () => { if (zodiac.value) set(zodiac.value.split('-').map(Number)); });
    const asked = [...new Set((location.hash.match(/^#n=([\d-]+)$/)?.[1] ?? '').split('-').map(Number))].filter((n) => n >= 1 && n <= 45);
    show();
    if (asked.length === 6) { set(asked); run(); }
  }

  // 명당 찾기: 지역이나 내 위치로 1등이 나온 자리를 고른다
  const near = document.getElementById('nearby');
  if (near) {
    const box = document.getElementById('shops');
    const [sido, gu] = [document.getElementById('sido'), document.getElementById('gu')];
    let table;
    const say = (text) => {
      const p = document.createElement('p');
      p.className = 'error';
      p.setAttribute('role', 'alert');
      p.textContent = text;
      box.replaceChildren(p);
    };
    const list = () => (table ??= fetch(document.body.dataset.assets + 'stores.tsv')
      .then((r) => { if (!r.ok) throw new Error(r.status); return r.text(); })
      .catch((e) => { table = undefined; throw e; }));
    const draw = async (head, call) => {
      try {
        const [x, t] = await Promise.all([load(), list()]);
        const bytes = new TextEncoder().encode(head + t);
        const at = x.data_ptr(bytes.length);
        new Uint8Array(x.memory.buffer, at, bytes.length).set(bytes);
        call(x);
        box.innerHTML = read(x);
      } catch {
        say('판매점 목록을 불러오지 못했어요. 인터넷 연결을 확인하고 다시 눌러 주세요.');
      }
      glide(box, () => box.focus({ preventScroll: true }));
    };
    const area = () => {
      const city = sido.selectedOptions[0].text;
      const name = gu.value === '' ? city : `${city} ${gu.selectedOptions[0].text}`;
      draw(name + '\n', (x) => x.shops_area(Number(sido.value), gu.value === '' ? -1 : Number(gu.value)));
    };
    sido.addEventListener('change', () => {
      const names = (sido.selectedOptions[0].dataset.gu ?? '').split(',').filter(Boolean);
      gu.replaceChildren(new Option(`${sido.selectedOptions[0].text} 전체`, ''), ...names.map((n, i) => new Option(n, i)));
      gu.hidden = names.length < 2;
      if (sido.value !== '') area();
    });
    gu.addEventListener('change', area);
    near.addEventListener('click', () => {
      const label = near.textContent;
      const done = () => { near.disabled = false; near.textContent = label; };
      const no = () => { done(); say('위치를 알 수 없어요. 휴대폰에서 위치 사용을 허락하거나 지역을 직접 골라 주세요.'); glide(box, () => box.focus({ preventScroll: true })); };
      if (!navigator.geolocation) { no(); return; }
      near.disabled = true;
      near.textContent = '위치를 찾고 있어요';
      navigator.geolocation.getCurrentPosition((p) => { done(); draw('', (x) => x.shops_near(p.coords.latitude, p.coords.longitude)); }, no, { timeout: 12000, maximumAge: 300000 });
    });
  }

  // 꿈 장면 찾기
  const q = document.getElementById('q');
  if (q) q.addEventListener('input', () => {
    const words = q.value.replace(/꿈|해몽/g, ' ').trim().split(/\s+/).filter(Boolean);
    // '여우가'처럼 조사가 붙은 말은 조사를 떼고 한 번 더 찾는다
    // 한 글자는 '새'가 '새끼'에 걸리지 않도록 낱말이 통째로 맞을 때만 센다
    const josa = '(에게|한테|이|가|을|를|은|는|에|에서|으로|로|의|나|이나|와|과|도)';
    const one = (keys, w) => new RegExp(`(^|\\s)${w}${josa}?(\\s|$)`).test(keys);
    const hit = (keys, w) => {
      const stem = w.replace(new RegExp(`${josa}$`), '') || w;
      return (w.length > 1 && keys.includes(w)) || (/^[가-힣]$/.test(stem) ? one(keys, stem) : keys.includes(stem));
    };
    const items = all('#scenes li').map((li) => [li, words.filter((w) => hit(li.dataset.keys, w)).length]);
    const most = Math.max(0, ...items.map(([, n]) => n));
    // 모든 낱말이 맞는 장면이 없으면 가장 많이 맞는 장면을 보여 준다
    items.forEach(([li, n]) => { li.hidden = words.length > 0 && (n === 0 || n < most); });
    all('.act').forEach((g) => { g.hidden = !g.querySelector('li:not([hidden])'); });
    const zoo = document.getElementById('zoo');
    if (zoo) zoo.hidden = words.length > 0;
    document.getElementById('none').hidden = !words.length || most > 0;
    document.getElementById('near').hidden = most === 0 || most === words.length;
  });
}
