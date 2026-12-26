#!/usr/bin/env python3
"""미니앱 '띠별 로또번호 추천'에서 뽑은 번호 가운데 1~3등이 몇 줄 나왔는지 세어 wins.json에 적는다.
번호는 Supabase에 회차와 번호만 모인다. 아래 키는 앱에도 들어가는 공개용이고, 번호를 넣거나 줄 수를 세는 것만 된다.
매일 한 번 물어보기 때문에 저장소가 쓰지 않는 것으로 처리되어 멈추는 것도 막는다."""
import json, pathlib, sys, urllib.request

HERE = pathlib.Path(__file__).parent
DB = "https://idfhkteoggeuthtjnleh.supabase.co/rest/v1/rpc/count_wins"
KEY = "sb_publishable_e-H0a6Y4SIhaEK5HoNEGUQ_pViVZdIS"
FIRST = 1257  # 번호를 모으기 시작한 회차


def count(r):
    body = json.dumps({"p_round": r["draw_no"], "p_nums": r["numbers"], "p_bonus": r["bonus_no"]}).encode()
    q = urllib.request.Request(DB, body, {"apikey": KEY, "Content-Type": "application/json", "User-Agent": "lotto-data"})
    with urllib.request.urlopen(q, timeout=30) as a: v = json.load(a)
    v = {k: v[k] for k in ("lines", "first", "second", "third")}
    if not all(isinstance(x, int) and x >= 0 for x in v.values()): raise ValueError(v)
    return v


def main():
    out = HERE / "wins.json"
    old = json.loads(out.read_text("utf-8")) if out.exists() else {}
    new = dict(old)
    rounds = sorted(int(p.stem) for p in (HERE / "results").glob("*.json"))
    todo = [n for n in rounds if n >= FIRST and str(n) not in old] or rounds[-1:]
    for no in todo:
        v = count(json.loads((HERE / f"results/{no}.json").read_text("utf-8")))
        print(f"{no}회: 뽑은 {v['lines']}줄 가운데 1등 {v['first']}, 2등 {v['second']}, 3등 {v['third']}")
        if no >= FIRST: new[str(no)] = v
    if new != old or not out.exists(): out.write_text(json.dumps(new, separators=(",", ":")) + "\n", "utf-8")


if __name__ == "__main__":
    try: main()
    except Exception as e:  # 저장소에 문제가 있어도 당첨번호 받기는 그대로 진행한다
        print(f"::warning::뽑은 번호 집계를 못 했어요: {type(e).__name__} {e}")
        if hasattr(e, "read"): print(e.read()[:300])
