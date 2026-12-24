"""미니앱이 읽는 로또 회차 자료를 채운다. (사이트 생성과는 따로 돈다)

  python3 lotto-data/update.py                빠진 회차를 찾아 받기
  python3 lotto-data/update.py --wait 40      새 회차가 다 올라올 때까지 최대 40분 기다리며 받기
  ROUND="1256 번호6개 보너스 1~5등당첨금 1~5등당첨자수" STORES="자동|이름|주소; 수동|이름|주소" python3 lotto-data/update.py
                                              직접 적기

동행복권 사이트는 약관 제12조에서 규칙적인 호출을 막고 있어 직접 부르지 않는다.
온전히 확인된 자료만 저장한다. 틀린 자료보다 늦는 편이 낫다.
"""
import datetime as dt, json, os, pathlib, re, sys, time, urllib.request

HERE = pathlib.Path(__file__).resolve().parent
SOURCE = "https://raw.githubusercontent.com/smok95/lotto/main"
FIRST = dt.date(2002, 12, 7)
KST = dt.timezone(dt.timedelta(hours=9))
RETRY_WEEKS = 8  # 판매점이 덜 올라온 회차를 다시 찾아보는 기간


def draw_date(no): return (FIRST + dt.timedelta(weeks=no - 1)).isoformat()


def last_done(now=None):
    """추첨이 끝난 마지막 회차. 토요일 저녁 8시 40분 이후를 끝난 것으로 본다."""
    now = (now or dt.datetime.now(KST)) - dt.timedelta(hours=20, minutes=40)
    return (now.date() - FIRST).days // 7 + 1


def get(path):
    try:
        with urllib.request.urlopen(f"{SOURCE}/{path}", timeout=20) as r: return json.load(r)
    except Exception: return None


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
        if not path.exists() and (r := clean_round(get(f"results/{no}.json"), no)): write(path, r)
    for no in range(max(1, last - RETRY_WEEKS + 1), last + 1):
        path = HERE / f"winning-stores/{no}.json"
        if not need_stores(no): continue
        first, have = read(HERE / f"results/{no}.json")["divisions"][0]["winners"], len(read(path) or [])
        s = clean_stores(get(f"winning-stores/{no}.json"))
        if s and have < len(s) <= first: write(path, s)
    return (HERE / f"results/{last}.json").exists() and not need_stores(last)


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
        end = time.time() + wait * 60
        before = set(HERE.glob("*/*.json"))
        while not update() and time.time() < end:
            if set(HERE.glob("*/*.json")) != before: break  # 받은 것부터 올리고, 나머지는 다음 실행에서 받는다
            time.sleep(60)
