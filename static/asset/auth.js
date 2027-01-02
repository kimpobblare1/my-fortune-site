// 이메일 인증. 비밀번호 없이, 메일로 받은 링크로만 들어온다.
import { firebaseConfig } from './config.js?v=20270102-3';
import { fireStore } from './store.js?v=20270102-3';

const KEY = 'asset-email';
const memo = {
  get() { try { return localStorage.getItem(KEY) || ''; } catch { return ''; } },
  set(v) { try { v ? localStorage.setItem(KEY, v) : localStorage.removeItem(KEY); } catch { /* 저장이 막힌 브라우저 */ } },
};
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
  const fb = await import('./firebase.js?v=20270102-3');
  const app = fb.initializeApp(config);
  const auth = fb.initializeAuth(app, { persistence: [fb.indexedDBLocalPersistence, fb.browserLocalPersistence] });
  auth.languageCode = 'ko';
  const db = fb.initializeFirestore(app, { localCache: fb.memoryLocalCache() });
  hook?.(fb, auth, db);
  return {
    lastEmail: memo.get,
    watch: fn => fb.onAuthStateChanged(auth, fn),
    async send(email) {
      await fb.sendSignInLinkToEmail(auth, email, { url: location.origin + location.pathname, handleCodeInApp: true });
      memo.set(email);
    },
    isLink: url => fb.isSignInWithEmailLink(auth, url),
    async enter(email, url) { await fb.signInWithEmailLink(auth, email, url); memo.set(''); },
    leave: () => fb.signOut(auth),
    store: user => fireStore(fb, db, user.email),
  };
}
