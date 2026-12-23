// 화면 조작만 맡는다. 운세와 번호 계산은 모두 Rust가 빌드할 때 끝낸다.
{
  const all = (s, el = document) => [...el.querySelectorAll(s)];
  const store = {
    get() { try { return localStorage.getItem('zodiac'); } catch { return null; } },
    set(v) { try { localStorage.setItem('zodiac', v); } catch { /* 저장이 막힌 브라우저 */ } },
  };

  // 띠 고르기: 고른 띠의 풀이와 번호만 보여 준다
  const slugs = all('[data-z]').map((e) => e.dataset.z);
  const choose = (slug) => {
    all('[data-z]').forEach((e) => e.classList.toggle('on', e.dataset.z === slug));
    all('[data-row]').forEach((e) => e.classList.toggle('on', e.dataset.row === slug));
    all('[data-pick]').forEach((e) => e.setAttribute('aria-pressed', e.dataset.pick === slug));
  };
  if (slugs.length) {
    const saved = store.get();
    choose(slugs.includes(saved) ? saved : slugs[0]);
    all('[data-pick]').forEach((b) => b.addEventListener('click', () => {
      choose(b.dataset.pick);
      store.set(b.dataset.pick);
      // 바뀐 풀이로 화면을 옮기고, 제목을 잠깐 칠해 바뀐 곳을 알린다
      const panel = document.querySelector('.read.on');
      const title = panel.querySelector('h2');
      panel.scrollIntoView({ block: 'start' });
      title.focus({ preventScroll: true });
      panel.classList.remove('fresh');
      void panel.offsetWidth;
      panel.classList.add('fresh');
    }));
    all('[data-back]').forEach((b) => b.addEventListener('click', () => {
      document.querySelector('.ask').scrollIntoView({ block: 'start' });
      document.querySelector('[data-pick][aria-pressed=true]').focus({ preventScroll: true });
    }));
  }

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

  // 꿈 장면 찾기
  const q = document.getElementById('q');
  if (q) q.addEventListener('input', () => {
    const words = q.value.replace(/꿈|해몽/g, ' ').trim().split(/\s+/).filter(Boolean);
    // '여우가'처럼 조사가 붙은 말은 조사를 떼고 한 번 더 찾는다
    const hit = (keys, w) => keys.includes(w) || keys.includes(w.replace(/(에게|한테|이|가|을|를|은|는|에)$/, '') || w);
    let shown = 0;
    all('#scenes li').forEach((li) => {
      li.hidden = !words.every((w) => hit(li.dataset.keys, w));
      if (!li.hidden) shown += 1;
    });
    all('.act').forEach((g) => { g.hidden = !g.querySelector('li:not([hidden])'); });
    const zoo = document.getElementById('zoo');
    if (zoo) zoo.hidden = words.length > 0;
    document.getElementById('none').hidden = shown > 0;
  });
}
