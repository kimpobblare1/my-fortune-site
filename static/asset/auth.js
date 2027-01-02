// 이메일 인증. 비밀번호 없이, 메일로 받은 링크로만 들어온다.
import { firebaseConfig } from './config.js?v=20270103-2';
import { fireStore } from './store.js?v=20270103-2';

const keep = key => ({
  get() { try { return localStorage.getItem(key) || ''; } catch { return ''; } },
  set(v) { try { v ? localStorage.setItem(key, v) : localStorage.removeItem(key); } catch { /* 저장이 막힌 브라우저 */ } },
});
const memo = keep('asset-email'), seen = keep('asset-seen');
// 마지막으로 쓴 때부터 24시간 동안 로그인을 유지한다
const DAY = 24 * 60 * 60 * 1000;
const touch = () => seen.set(String(Date.now()));
const old = () => { const t = +seen.get(); return t > 0 && Date.now() - t > DAY; };
const WHY = {
  'auth/invalid-email': '이메일 주소를 다시 확인해 주세요.',
  'auth/missing-email': '이메일 주소를 적어 주세요.',
  'auth/quota-exceeded': '오늘 보낼 수 있는 로그인 메일을 다 썼어요. 내일 다시 받아 주세요.',
  'auth/too-many-requests': '요청이 많아서 잠깐 막혔어요. 몇 분 뒤에 다시 해 주세요.',
  'auth/invalid-action-code': '이미 썼거나 오래된 링크예요. 새 메일을 받아 주세요.',
  'auth/expired-action-code': '시간이 지난 링크예요. 새 메일을 받아 주세요.',
  'auth/network-request-failed': '인터넷 연결을 확인하고 다시 해 주세요.',
  'auth/unauthorized-continue-uri': '파이어베이스의 승인된 도메인에 이 사이트 주소가 없어요.',
  'auth/operation-not-allowed': '파이어베이스에서 이메일 링크 로그인이 꺼져 있어요.',
};
export const reason = e => WHY[e?.code] || `로그인하지 못했어요. (${e?.code || '알 수 없는 오류'})`;

export async function connect(config = firebaseConfig, hook) {
  if (!config) return null;
  const fb = await import('./firebase.js?v=20270103-2');
  const app = fb.initializeApp(config);
  const auth = fb.initializeAuth(app, { persistence: [fb.indexedDBLocalPersistence, fb.browserLocalPersistence] });
  auth.languageCode = 'ko';
  const db = fb.initializeFirestore(app, { localCache: fb.memoryLocalCache() });
  hook?.(fb, auth, db);
  return {
    lastEmail: memo.get,
    watch(fn) {
      let expired = false;
      const check = () => { if (auth.currentUser && old()) { expired = true; seen.set(''); fb.signOut(auth); return true; } return false; };
      const used = () => { if (auth.currentUser && !check()) touch(); };
      fb.onAuthStateChanged(auth, u => {
        if (u && check()) return;
        if (u) touch();
        fn(u, expired); expired = false;
      });
      setInterval(check, 60000);
      for (const e of ['pointerdown', 'keydown']) addEventListener(e, used, { passive: true });
      document.addEventListener('visibilitychange', () => { if (!document.hidden) used(); });
    },
    async send(email) {
      await fb.sendSignInLinkToEmail(auth, email, { url: location.origin + location.pathname, handleCodeInApp: true });
      memo.set(email);
    },
    isLink: url => fb.isSignInWithEmailLink(auth, url),
    async enter(email, url) { touch(); await fb.signInWithEmailLink(auth, email, url); memo.set(email); },
    leave: () => fb.signOut(auth),
    store: user => fireStore(fb, db, user.email),
  };
}
