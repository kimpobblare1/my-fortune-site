"""미니앱이 읽는 로또 회차 자료를 채운다. (사이트 생성과는 따로 돈다)

  python3 lotto-data/update.py                빠진 회차를 찾아 받기
  python3 lotto-data/update.py --wait 40      새 회차가 올라올 때까지 최대 40분 기다리며 받기.
                                              토요일 저녁 6시 10분 이후에 시작하면 추첨이 끝날 때까지 먼저 기다린다
  ROUND="1256 번호6개 보너스 1~5등당첨금 1~5등당첨자수" STORES="자동|이름|주소; 수동|이름|주소" python3 lotto-data/update.py
                                              직접 적기

동행복권 사이트는 약관 제12조에서 규칙적인 호출을 막고 있어 직접 부르지 않는다.
공개 자료 두 곳(SOURCE, SECOND)을 보고 먼저 올라온 쪽을 쓴다. 번호와 당첨금을 먼저 저장하고, 판매점은 올라오는 대로 따로 채운다.
온전히 확인된 자료만 저장한다. 틀린 자료보다 늦는 편이 낫다.
"""
import datetime as dt, json, os, pathlib, re, sys, time, urllib.request

HERE = pathlib.Path(__file__).resolve().parent
SOURCE = "https://raw.githubusercontent.com/smok95/lotto/main"
SECOND = "https://raw.githubusercontent.com/visionary153/lotto-api/main"  # 추첨일 저녁 8시 50분쯤 올라온다. 이용 정책상 자유롭게 쓸 수 있고, 잦은 호출은 삼가야 한다
FIRST = dt.date(2002, 12, 7)
KST = dt.timezone(dt.timedelta(hours=9))
RETRY_WEEKS = 8  # 판매점이 덜 올라온 회차를 다시 찾아보는 기간


def draw_date(no): return (FIRST + dt.timedelta(weeks=no - 1)).isoformat()


def last_done(now=None):
    """추첨이 끝난 마지막 회차. 토요일 저녁 8시 40분 이후를 끝난 것으로 본다."""
    now = (now or dt.datetime.now(KST)) - dt.timedelta(hours=20, minutes=40)
    return (now.date() - FIRST).days // 7 + 1


def get(path, base=SOURCE):
    try:
        with urllib.request.urlopen(f"{base}/{path}", timeout=20) as r: return json.load(r)
    except Exception: return None


def fetch_round(no):
    """빨리 올라오는 SECOND를 먼저 본다. 두 곳에 다 있는데 번호가 다르면 믿지 않고 기다린다"""
    slow = clean_round(get(f"results/{no}.json"), no)
    try:
        v = get(f"results/{no}.json", SECOND)
        fast = clean_round({"draw_no": v["round"], "date": v["date"], "numbers": v["numbers"], "bonus_no": v["bonus"], "divisions": sorted(v["ranks"], key=lambda d: d["rank"])}, no)
    except (KeyError, TypeError): fast = None
    if fast and slow and any(fast[k] != slow[k] for k in ("numbers", "bonus_no")):
        print(f"{no}회: 두 자료의 번호가 달라요")
        return None
    return fast or slow


def fetch_stores(no, first):
    """두 곳 가운데 더 많이 올라온 쪽. 1등 수보다 많으면 믿지 않는다"""
    one = clean_stores(get(f"winning-stores/{no}.json"))
    if one and len(one) == first: return one
    try:
        v = get(f"stores/{no}.json", SECOND)
        two = clean_stores([{"combination": s["method"], "name": s["name"], "address": s["address"]} for s in v["stores"]]) if v["round"] == no else None
    except (KeyError, TypeError): two = None
    return max((s for s in (one, two) if s and len(s) <= first), key=len, default=None)


def clean_round(v, no):
    """앱이 읽는 모양으로 다듬는다. 덜 집계됐거나 이상하면 None"""
    try:
        n, b, div = sorted(v["numbers"]), v["bonus_no"], v["divisions"]
        if v["draw_no"] != no or not v["date"].startswith(draw_date(no)): return None
        if len(n) != 6 or len({*n, b}) != 7 or not all(type(x) is int and 1 <= x <= 45 for x in [*n, b]) or len(div) != 5: return None
        div = [{"prize": int(d.get("prize", 0)), "winners": int(d.get("winners", 0))} for d in div]
    except (KeyError, TypeError, ValueError, AttributeError): return None
    if not div[4]["winners"] or any((not d["prize"]) != (not d["winners"]) for d in div): return None
    return {"draw_no": no, "date": draw_date(no), "numbers": n, "bonus_no": b, "divisions": div}


def clean_stores(v):
    try: out = [{k: " ".join(s[k].split()) for k in ("combination", "name", "address")} for s in v]
    except (KeyError, TypeError, AttributeError): return None
    return out if out and all(all(s.values()) for s in out) else None


def read(path): return json.loads(path.read_text("utf-8")) if path.exists() else None


def write(path, v):
    path.write_text(json.dumps(v, ensure_ascii=False, separators=(",", ":")) + "\n", "utf-8")
    print("저장:", path.relative_to(HERE))


def need_stores(no):
    r = read(HERE / f"results/{no}.json")
    return max(0, r["divisions"][0]["winners"] - len(read(HERE / f"winning-stores/{no}.json") or [])) if r else 0


def update():
    """빠진 것을 받고, 마지막 회차가 다 갖춰졌는지 돌려준다"""
    last = last_done()
    for no in range(1, last + 1):
        path = HERE / f"results/{no}.json"
        if not path.exists() and (r := fetch_round(no)): write(path, r)
    for no in range(max(1, last - RETRY_WEEKS + 1), last + 1):
        path = HERE / f"winning-stores/{no}.json"
        if not need_stores(no): continue
        first, have = read(HERE / f"results/{no}.json")["divisions"][0]["winners"], len(read(path) or [])
        s = fetch_stores(no, first)
        if s and have < len(s): write(path, s)
    return (HERE / f"results/{last}.json").exists() and not need_stores(last)


def until_draw(now=None):
    """토요일 추첨 전에 시작했으면 기다릴 시간(초). 너무 일찍(저녁 6시 10분 전) 시작했으면 None"""
    now = now or dt.datetime.now(KST)
    if now.weekday() != 5 or now.time() >= dt.time(20, 44): return 0
    return None if now.time() < dt.time(18, 10) else int((now.replace(hour=20, minute=44, second=0) - now).total_seconds())


def by_hand(text, stores):
    n = [int(x) for x in re.findall(r"\d+", text)]
    if len(n) != 18: sys.exit("회차 1개, 번호 6개, 보너스 1개, 당첨금 5개, 당첨자 수 5개를 띄어쓰기로 적어 주세요 (금액에 쉼표 없이)")
    no = n[0]
    if not 1 <= no <= last_done(): sys.exit(f"{no}회는 아직 추첨 전이에요")
    r = clean_round({"draw_no": no, "date": draw_date(no), "numbers": n[1:7], "bonus_no": n[7], "divisions": [{"prize": p, "winners": w} for p, w in zip(n[8:13], n[13:])]}, no)
    if not r: sys.exit("번호나 당첨금이 맞지 않아요. 다시 확인해 주세요")
    s = None
    if stores.strip():
        rows = [x.split("|") for x in stores.split(";") if x.strip()]
        s = clean_stores([dict(zip(("combination", "name", "address"), x)) for x in rows])
        if not s or len(s) > r["divisions"][0]["winners"]: sys.exit("판매점은 '자동|이름|주소; 수동|이름|주소'처럼 적어 주세요")
    write(HERE / f"results/{no}.json", r)
    if s: write(HERE / f"winning-stores/{no}.json", s)


if __name__ == "__main__":
    if os.environ.get("ROUND", "").strip():
        by_hand(os.environ["ROUND"], os.environ.get("STORES", ""))
    else:
        wait = int(sys.argv[sys.argv.index("--wait") + 1]) if "--wait" in sys.argv else 0
        rest = until_draw() if wait else 0
        if rest is None: sys.exit(print("추첨까지 많이 남아서 다음 예약에 맡겨요"))
        time.sleep(rest)
        end = time.time() + wait * 60
        before = set(HERE.glob("*/*.json"))
        while not update() and time.time() < end:
            if set(HERE.glob("*/*.json")) != before: break  # 받은 것부터 올리고, 나머지는 다음 실행에서 받는다
            time.sleep(120)
