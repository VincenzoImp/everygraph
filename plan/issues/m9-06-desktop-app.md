---
title: Desktop application
milestone: 0.x · Interfaces
labels: type:feature, area:viewer, P2, risk:low, size:L, later
---
**Goal.** Analysts who use neither a terminal nor Python go from a file to a shared map by double-click, with native file access and the out-of-core engine.

**Context**
- The browser tier ({{#m9-01-browser-tier}}) is bound by the 4 GiB Wasm memory and cannot use out-of-core storage.
- The notes and session files of {{#v02-02-notes-session-history}} are what a desktop project file holds (r10 W3).

**Design**
- Production practice: Tauri shells around a web UI and a native core (as Gephi Lite and many data tools do with Electron or Tauri).
- A Tauri shell around the viewer and the native engine: live mode without a visible server.
- Open or drop CSV, Parquet or `.eg`; ingest with the plan block and progress; map, search, export.
- Signed installers for Windows, macOS and Linux; auto-update. Signing certificates need the owner's hands.
- A project file holding the views, notes and session history of {{#v02-02-notes-session-history}}.

**Acceptance criteria**
- [ ] A scripted UI test (Tauri's WebDriver) goes from a CSV to an exported map with no terminal, on Linux, macOS and Windows runners.
- [ ] Installers build in CI; signing is wired and runs when the owner provides certificates.
- [ ] A project file reopens the same views and notes (test).

**Depends on** {{#m5-08-live-mode}}, {{#m5-04-search-index}}, {{#v02-02-notes-session-history}}, {{#m8-08-release}}
