# Build references.bib from OpenAlex records for each card (doi, else arXiv DOI).
import json, os, re, sys, time, urllib.request, urllib.parse
cards = sys.argv[1]; out = sys.argv[2]
def get(url):
    for i in range(3):
        try:
            with urllib.request.urlopen(urllib.request.Request(url, headers={"User-Agent": "everygraph-review"}), timeout=30) as r:
                return json.load(r)
        except Exception as e:
            time.sleep(2)
    return None
entries, log = [], []
for f in sorted(os.listdir(cards)):
    t = open(os.path.join(cards, f)).read()
    cid = f[:-3]
    doi = re.search(r"^doi: (10\.[^\s]+)", t, re.M)
    ax = re.search(r"^arxiv: ([0-9a-z./-]+[0-9])", t, re.M)
    key = doi.group(1) if doi else (f"10.48550/arXiv.{ax.group(1)}" if ax else None)
    if not key:
        log.append(f"{cid}\tno-id"); continue
    w = get("https://api.openalex.org/works/doi:" + urllib.parse.quote(key))
    if not w and ax:
        key = f"10.48550/arXiv.{ax.group(1)}"; w = get("https://api.openalex.org/works/doi:" + urllib.parse.quote(key))
    if not w:
        log.append(f"{cid}\tnot-found\t{key}"); continue
    authors = " and ".join(a["author"]["display_name"] for a in w.get("authorships", []))
    src = ((w.get("primary_location") or {}).get("source") or {}).get("display_name") or ""
    e = (f"@article{{{cid},\n  title = {{{w.get('title')}}},\n  author = {{{authors}}},\n  year = {{{w.get('publication_year')}}},\n"
         f"  journal = {{{src}}},\n  doi = {{{(w.get('doi') or '').replace('https://doi.org/','')}}},\n  note = {{OpenAlex {w['id'].split('/')[-1]}}}\n}}\n")
    entries.append(e); log.append(f"{cid}\t{w['id'].split('/')[-1]}\t{key}")
    time.sleep(0.2)
open(out, "w").write("% From the OpenAlex API (api.openalex.org/works/doi:...), 2026-11-30.\n\n" + "\n".join(entries))
print("\n".join(log))
