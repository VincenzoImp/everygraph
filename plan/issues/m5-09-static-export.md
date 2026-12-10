---
title: A shared map opens from any static host: the export, the page beside it and the hosting recipes
milestone: F4 · The map
labels: type:feature, area:map, P0, risk:low, size:L
---
**Goal.** "Here is the map, open the link": a map exported with `reveal=` is one `.egmap` file and a `viewer.html` beside it, and the two open from the cheapest static hosting, from a local folder and inside another page, with the documented recipes checked by scripts.

**Context.**
- The command and the method are {{#f4-04-map-entry-points}}'s (`everygraph map GRAPH --out FILE --reveal full|summary`, `m.export(path, reveal=…)`); this issue builds the export they call. `reveal` is required, and leaving it out is an error that gives the two ways forward (`docs/api-sketch.md` § 3.8).
- `reveal="summary"` writes what {{#m5-15-summary-export}} specifies; the share dialog and the caption state k (decided 2026-11-25, `docs/research/README.md` H1).
- The page a recipient sees, the embed and the share image are approved (`design/preview/style/export.html` § 3, § 4, § 7).
- A browser does not let a page opened from `file://` fetch another local file, so "open the folder" needs the `File` API or a local server; a static host must answer range requests, and a host on another origin must send CORS headers for the `Range` header.
- Hosts differ in what they take: GitHub Pages refuses a file above 100 MB and a site above 1 GB (its documented limits); object stores (S3, R2, GCS) take any size and need a CORS rule. A full Friendster map is several GB (the lab's was 6.84 GB), so it cannot go to Pages.

**Design.** Production practice: PMTiles (one file on any range-request host, with its documented recipes for S3, R2, GCS, nginx and Caddy, and their CORS rules); Datasette Lite and Observable's embeds (one page that loads a static file); kepler.gl's single-file HTML export.
- **The export** (Map lane): `reveal="full"` copies the working map's bytes; `reveal="summary"` builds the summary of {{#m5-15-summary-export}}. Written as `FILE.partial` and renamed, with `viewer.html` beside it written last; a stop leaves neither (`docs/ux-contract.md` § 5.1). The plan shows the output's size before anything is written, computed from counts (entities per zoom, bytes per entity), never from a timer; no other "detail preset" is built unless the owner chooses one in `design/preview/map.md` § M4.
- **`viewer.html`** (Viewer lane): the self-contained page of {{#m5-05-viewer-core}}, which opens the `.egmap` beside it by a relative URL, or a file chosen through the `File` API when the page was opened from `file://`. The same page serves `everygraph open` ({{#f4-04-map-entry-points}}).
- **How the built page reaches the binary and the wheel**: the viewer's build output is one generated file kept in the tree and checked against a fresh build by the viewer's check, as `design/system/tokens.json` is checked against `tokens.css`; the crates embed it. So `cargo build` needs no Node, and one path serves development and release.
- **Embedding**: an `<iframe>` snippet (the share dialog's) and a web component; the embed keeps the caption (`export.html` § 4).
- **Recipes**, each a documentation page and a script that serves a map and opens it in Playwright: a plain nginx configuration and an S3-compatible store (MinIO), both on `127.0.0.1` on this host; GitHub Pages with its size limits and the note that Git LFS files are not served by Pages; R2 and GCS as S3-compatible stores with their CORS rules, marked as not run by us unless an account exists.
- **A public copy** of the lj map (and of a Friendster summary if it fits the limits) on the organization's GitHub Pages is a public act: announced in `docs/STATE.md` first (`CLAUDE.md` § 8). A public full Friendster map needs an object store account: the owner's hands, no money without their choice.

**Decisions.** ADR 0018 is amended with the export's form (one file and one page; range requests and CORS as the only needs of a host) and with how the built viewer reaches the binary. Rows of `design/DECISIONS.md` after the owner's choices in `design/preview/map.md`: § M4 (detail presets or none; the words of the export's result block), § M5 (opening a shared folder: the page's file picker, and `everygraph open FILE.egmap`), § M6 (the embed's element name).

**Lane.** Two lanes (`docs/ROADMAP.md`, "F3's and F4's lanes"): the export and its size estimate in the Map lane's block 5 with {{#m5-15-summary-export}} (`everygraph-map`); `viewer.html`, the embed and the recipes in the Viewer lane's block 5 (`viewer/`, the docs pages, the recipe scripts).

**Acceptance criteria**
- [ ] The export writes `FILE` and `viewer.html` beside it for `reveal="full"` and `reveal="summary"`; a full export's map equals the working map byte for byte, and a summary is {{#m5-15-summary-export}}'s; a stop or a failed write leaves no `FILE`, no `viewer.html` and no partial file (the interruption hook and the fault-injecting sink)
- [ ] The size shown before the export is an upper bound of the written file's size on every oracle graph, lj and orkut, for both values of `reveal`, and the gap is recorded (test)
- [ ] The exported folder of lj opens in Playwright from nginx and from the S3-compatible store with range requests and CORS from another origin, in Chromium and Firefox and in phone emulation; first-view bytes and requests recorded
- [ ] Opened from `file://`, `viewer.html` says in the decided words how to open the map beside it, and opens it through the file picker (Playwright)
- [ ] The iframe snippet and the web component show the map with its caption inside a page of another origin (Playwright)
- [ ] The Friendster map opens from a static server that answers only range requests (nginx on this host); the public copies are listed in `docs/STATE.md` with what was announced
- [ ] The documentation page gives the recipes, each verified end to end by its script or marked as not run by us
- [ ] The embedded `viewer.html` equals a fresh build of the viewer (the viewer's check fails on a stale file)

**Depends on** {{#m5-03-tile-builder}}, {{#m5-05-viewer-core}}, {{#m5-15-summary-export}}, {{#f4-01-egmap-freeze}}

**Design reference (decided 2026-11-25, `design/DECISIONS.md`).** The page a recipient sees, the embed and the share image are in `design/preview/style/export.html`. At export the user chooses what the map reveals (`choices.md` C3): full (ids and the links shown) or summary only (regions and counts). For the owner's eye: `design/preview/map.md` § M4–M6.
