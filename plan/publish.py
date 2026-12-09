#!/usr/bin/env python3
"""Publish the plan to GitHub: labels, milestones and issues. Idempotent: re-running updates title,
body, labels and milestone of issues already published (matched through published.json, else by title).
An issue is sent again only when its payload differs from the last one this clone sent: the hash of
each is kept in everygraph-published.json in the common git directory, never committed. Remove that
file to send every issue again, after an edit made on GitHub by hand.

usage: publish.py OWNER/REPO [--dry-run]

Reads labels.json, milestones.json and issues/*.md next to this file. Labels follow labels.json:
each gets its colour and description, and a label it does not list is deleted. Each issue file
starts with a front matter block:
    ---
    title: ...
    milestone: M1 — ...
    labels: area:storage, type:feature, P0
    ---
    <markdown body>
The validation, which --dry-run runs alone: every label and milestone is known, titles are
unique, every '{{#slug}}' names a file, and no open issue but a milestone close waits
("**Depends on**") on an open issue of a lower priority.
Files are published in filename order, so issue numbers follow the plan order. A '{{#slug}}'
placeholder in a body is replaced with the issue number of the file whose name is slug
(two passes: create everything, then patch bodies that contain references).

A run that writes published.json ends with the checks that read GitHub's closed issues, which
change with no change of the tree: docs/tools/check_adrs.py and docs/tools/check_drift.py with
--github, and no open box in a closed issue's file (tools/merge.sh refuses a pull request that
would close one). It exits 1, listing the findings, when one fails.

What this script does not do:
- It never closes or deletes an issue. A file that is removed leaves its GitHub issue open and
  unowned, drops its number from published.json, and breaks every '{{#slug}}' that cites it.
  So an issue that is merged into another keeps its file, which says where its scope went, and
  the GitHub issue is closed by hand.
- A renamed file keeps its issue only while its title is unchanged (the fallback match). Rename
  and retitle in two separate runs, or edit published.json in the same commit.
- The title is the text after 'title:', taken literally: do not quote it.
The file name is a stable identifier. The milestone and labels of the front matter are the truth,
also for a file whose prefix names an earlier milestone (for example m3-09, now in M9).
"""
import hashlib, json, pathlib, subprocess, sys, re, time
from urllib.parse import quote

repo = sys.argv[1]; dry = "--dry-run" in sys.argv
here = pathlib.Path(__file__).parent


def gh(*args, inp=None):
    r = subprocess.run(["gh", "api", *args], input=inp, capture_output=True, text=True)
    if r.returncode:
        raise SystemExit(f"gh api {' '.join(args)[:200]}\n{r.stderr}")
    return json.loads(r.stdout) if r.stdout.strip() else None


def paged(path):
    out, page = [], 1
    while True:
        chunk = gh(f"{path}{'&' if '?' in path else '?'}per_page=100&page={page}")
        out += chunk
        if len(chunk) < 100:
            return out
        page += 1


def parse(path):
    text = path.read_text()
    m = re.match(r"---\n(.*?)\n---\n(.*)", text, re.S)
    if not m:
        raise SystemExit(f"{path}: missing front matter")
    meta = dict(line.split(":", 1) for line in m.group(1).splitlines() if ":" in line)
    meta = {k.strip(): v.strip() for k, v in meta.items()}
    return {"slug": path.stem.split("-", 1)[0] if False else path.stem, "title": meta["title"],
            "milestone": meta.get("milestone"), "labels": [x.strip() for x in meta.get("labels", "").split(",") if x.strip()],
            "body": m.group(2).strip() + "\n"}


issues = [parse(p) for p in sorted((here / "issues").glob("*.md"))]
labels = json.loads((here / "labels.json").read_text())
milestones = json.loads((here / "milestones.json").read_text())

known_labels = {l["name"] for l in labels}
known_ms = {m["title"] for m in milestones}
for i in issues:
    for l in i["labels"]:
        assert l in known_labels, f"{i['slug']}: unknown label {l}"
    assert i["milestone"] in known_ms, f"{i['slug']}: unknown milestone {i['milestone']}"
titles = [i["title"] for i in issues]
assert len(set(titles)) == len(titles), "duplicate titles"
slugs = {i["slug"] for i in issues}
for i in issues:
    for ref in re.findall(r"\{\{#([^}]+)\}\}", i["body"]):
        assert ref in slugs, f"{i['slug']}: unknown reference {ref}"
# A priority never waits on a lower one (labels.json: no P0 issue waits for a P1). An
# issue is open while its file has an open box: a closed issue has none (checked below).
# The dependencies are those of plan/next.py: the "**Depends on**" and "**Blocked by" lines.
# A milestone close waits on its whole milestone by design, so it is not checked.
by_slug = {i["slug"]: i for i in issues}
rank = lambda i: next((p for p in ("P0", "P1", "P2") if p in i["labels"]), "P9")  # noqa: E731
inversions = []
for i in issues:
    if "type:epic" in i["labels"] or i["slug"].endswith("-close") or "- [ ]" not in i["body"]:
        continue
    for line in i["body"].splitlines():
        if line.startswith(("**Depends on**", "**Blocked by")):
            for ref in re.findall(r"\{\{#([^}]+)\}\}", line):
                d = by_slug[ref]
                if "- [ ]" in d["body"] and rank(d) > rank(i):
                    inversions.append(f"  {i['slug']} ({rank(i)}) waits on {ref} ({rank(d)})")
if inversions:
    raise SystemExit("an open issue waits on one of a lower priority: raise the blocker's priority, "
                     "or lower the waiting issue's, or drop the dependency:\n" + "\n".join(inversions))
print(f"{len(issues)} issues, {len(milestones)} milestones, {len(labels)} labels validated")
if dry:
    for m in milestones:
        print(f"  {m['title']}: {sum(i['milestone'] == m['title'] for i in issues)} issues")
    sys.exit(0)

# labels.json is the truth for labels: each is created or brought to its colour and
# description, and a label it no longer lists is deleted from the repository.
have = {l["name"]: l for l in paged(f"repos/{repo}/labels")}
for l in labels:
    fields = ["-f", f"color={l['color']}", "-f", f"description={l.get('description', '')}"]
    if l["name"] not in have:
        gh(f"repos/{repo}/labels", "-f", f"name={l['name']}", *fields)
    elif (have[l["name"]]["color"], have[l["name"]]["description"] or "") != (l["color"], l.get("description", "")):
        gh(f"repos/{repo}/labels/{quote(l['name'])}", "-X", "PATCH", *fields)
for name in have.keys() - known_labels:
    gh(f"repos/{repo}/labels/{quote(name)}", "-X", "DELETE")
    print(f"label deleted: {name}")
ms = {m["title"]: m["number"] for m in paged(f"repos/{repo}/milestones?state=all")}
for m in milestones:
    if m["title"] not in ms:
        ms[m["title"]] = gh(f"repos/{repo}/milestones", "-f", f"title={m['title']}", "-f", f"description={m['description']}")["number"]
all_issues = [i for i in paged(f"repos/{repo}/issues?state=all") if "pull_request" not in i]
existing = {i["title"]: i["number"] for i in all_issues}
closed = {i["number"] for i in all_issues if i["state"] == "closed"}
known = json.loads((here / "published.json").read_text()) if (here / "published.json").exists() else {}
numbers = {}
for i in issues:
    # published.json (slug -> number) survives title edits; fall back to the exact title
    if i["slug"] in known or i["title"] in existing:
        numbers[i["slug"]] = known.get(i["slug"], existing.get(i["title"]))
        continue
    payload = {"title": i["title"], "body": i["body"], "labels": i["labels"], "milestone": ms[i["milestone"]]}
    numbers[i["slug"]] = gh(f"repos/{repo}/issues", "--input", "-", inp=json.dumps(payload))["number"]
    print(f"#{numbers[i['slug']]} {i['title']}")
    time.sleep(1.2)   # stay clear of secondary rate limits
common = pathlib.Path(subprocess.run(["git", "rev-parse", "--path-format=absolute", "--git-common-dir"],
                                     cwd=here, capture_output=True, text=True, check=True).stdout.strip())
sent_file = common / "everygraph-published.json"
sent = json.loads(sent_file.read_text()) if sent_file.exists() else {}
patched = 0
for i in issues:
    body = re.sub(r"\{\{#([^}]+)\}\}", lambda m: f"#{numbers[m.group(1)]}", i["body"])
    payload = {"title": i["title"], "body": body, "labels": i["labels"], "milestone": ms[i["milestone"]]}
    key, digest = f"{repo}#{numbers[i['slug']]}", hashlib.sha256(json.dumps(payload, sort_keys=True).encode()).hexdigest()
    if sent.get(key) == digest:
        continue
    gh(f"repos/{repo}/issues/{numbers[i['slug']]}", "-X", "PATCH", "--input", "-", inp=json.dumps(payload))
    sent[key] = digest
    sent_file.write_text(json.dumps(sent, indent=1))
    patched += 1
    time.sleep(0.5)
(here / "published.json").write_text(json.dumps(numbers, indent=1))
print(f"published: {len(numbers)} issues, {patched} sent")
# published.json is what the citations are checked against: a push of a version that breaks
# them turns the docs checks red on dev and on every open pull request.
sys.path.insert(0, str(here.parent / "docs" / "tools"))
import check_adrs, check_drift
for name, check in (("check_adrs", check_adrs.check), ("check_drift", check_drift.check)):
    errors, _ = check(here.parent.resolve(), closed=closed)
    if errors:
        raise SystemExit(f"docs/tools/{name}.py --github fails with this published.json; fix "
                         "these before you push:\n" + "\n".join(f"  {e}" for e in errors))
print("done: docs/tools/check_adrs.py and check_drift.py --github pass")
# A closed issue holds no open box: each one is met (ticked) or moved to an open issue.
open_boxes = {i["slug"]: len(re.findall(r"^- \[ \] ", i["body"], re.M)) for i in issues}
stale = [f"  {slug} (#{numbers[slug]}): {k} open" for slug, k in open_boxes.items()
         if k and numbers[slug] in closed]
if stale:
    raise SystemExit("closed issues with open boxes: tick each met box with its evidence, move "
                     "the rest to an open issue, or reopen the issue:\n" + "\n".join(stale))
print("done: no closed issue has an open box")
