#!/usr/bin/env python3
"""Citation graph around seeds from the Semantic Scholar API (backward and forward).
Same idea and output columns as review-2026-12/tools/citegraph.py, which uses OpenAlex;
this one exists because OpenAlex's shared daily budget was spent on 2026-11-30.

    s2graph.py seeds.txt out.tsv [--hops 1] [--keywords a,b] [--top 300] [--expand 20]
"""
import argparse, hashlib, json, os, sys, time, urllib.parse, urllib.request, urllib.error

API = "https://api.semanticscholar.org/graph/v1"
CACHE = os.path.join(os.path.dirname(os.path.abspath(__file__)), "cache")
PF = "paperId,title,year,venue,externalIds,citationCount,openAccessPdf,abstract"

def get(url):
    key = os.path.join(CACHE, hashlib.sha256(url.encode()).hexdigest() + ".json")
    if os.path.exists(key):
        return json.load(open(key))
    for attempt in range(8):
        try:
            req = urllib.request.Request(url, headers={"User-Agent": "everygraph-research/0.1"})
            with urllib.request.urlopen(req, timeout=60) as r:
                data = json.load(r)
            json.dump(data, open(key, "w"))
            time.sleep(1.2)
            return data
        except urllib.error.HTTPError as e:
            if e.code == 404:
                json.dump(None, open(key, "w")); return None
            time.sleep(min(60, 3 * 2 ** attempt))
        except Exception:
            time.sleep(min(60, 3 * 2 ** attempt))
    print("failed:", url, file=sys.stderr)
    return None

def resolve(seed):
    s = seed.strip()
    if s.lower().startswith("arxiv:"):
        return get(f"{API}/paper/ARXIV:{s.split(':',1)[1]}?fields={PF}")
    if s.startswith("10."):
        return get(f"{API}/paper/DOI:{s}?fields={PF}")
    r = get(f"{API}/paper/search/match?query={urllib.parse.quote(s)}&fields={PF}")
    d = (r or {}).get("data") or []
    return d[0] if d else None

def edges(pid, kind):
    f = "citedPaper" if kind == "references" else "citingPaper"
    out, off = [], 0
    while off < 2000:
        r = get(f"{API}/paper/{pid}/{kind}?fields={PF}&limit=500&offset={off}")
        if not r or not r.get("data"):
            break
        out += [x[f] for x in r["data"] if x.get(f) and x[f].get("paperId")]
        if r.get("next") is None:
            break
        off = r["next"]
    return out

def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("seeds"); ap.add_argument("out")
    ap.add_argument("--hops", type=int, default=1)
    ap.add_argument("--keywords", default="")
    ap.add_argument("--top", type=int, default=300)
    ap.add_argument("--expand", type=int, default=20)
    a = ap.parse_args()
    os.makedirs(CACHE, exist_ok=True)
    kws = [k.strip().lower() for k in a.keywords.split(",") if k.strip()]
    seeds = []
    for line in open(a.seeds):
        line = line.split("#", 1)[0].strip()
        if not line:
            continue
        p = resolve(line)
        if not p:
            print("unresolved seed:", line, file=sys.stderr); continue
        print(f"seed: {line[:60]!r} -> {p.get('title','')[:70]!r} ({p.get('year')})", file=sys.stderr)
        seeds.append(p)
    seed_ids = {p["paperId"] for p in seeds}
    cand = {}
    def visit(frontier, hop):
        for p in frontier:
            for kind in ("references", "citations"):
                for c in edges(p["paperId"], kind):
                    if c["paperId"] in seed_ids:
                        continue
                    e = cand.setdefault(c["paperId"], {"p": c, "links": set(), "hop": hop})
                    e["links"].add(("<" if kind == "references" else ">") + (p.get("title") or "")[:40])
    def score(e):
        p = e["p"]; text = ((p.get("title") or "") + " " + (p.get("abstract") or "")).lower()
        kw = sum(1 for k in kws if k in text)
        rec = max(0, (p.get("year") or 2000) - 2010) / 16
        return len(e["links"]) * 2 + kw + rec - (e["hop"] - 1)
    visit(seeds, 1)
    for h in range(2, a.hops + 1):
        best = sorted(cand.values(), key=score, reverse=True)[: a.expand]
        visit([e["p"] for e in best], h)
    rows = sorted(cand.values(), key=score, reverse=True)[: a.top]
    with open(a.out, "w") as f:
        f.write("score\thop\tlinks\tyear\tvenue\ttitle\tdoi\tarxiv\ts2id\tcitations\toa_pdf\n")
        for e in rows:
            p = e["p"]; ids = p.get("externalIds") or {}
            f.write("\t".join(str(x) for x in [round(score(e), 2), e["hop"], len(e["links"]), p.get("year"),
                (p.get("venue") or "")[:40], (p.get("title") or "").replace("\t", " "), ids.get("DOI", ""),
                ids.get("ArXiv", ""), p["paperId"], p.get("citationCount"),
                ((p.get("openAccessPdf") or {}).get("url") or "")]) + "\n")
    print(f"seeds {len(seeds)}, candidates {len(cand)}, written {len(rows)}", file=sys.stderr)

if __name__ == "__main__":
    main()
