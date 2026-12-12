# Graphical database viewers: every candidate considered (as it stood on 2026-12-12)

Copied from the comparison run for the author; the URLs below were the local trial (stopped 2026-12-19 20:00 CET), not a service of this repository. The record is tad-engine's research `graphical-db-viewers`.

Each running viewer shows **linux-phone-oco's docs base** (origin/main 62a7760), read-only.

**The data.** One base: 44 tables, 32 declared references. A throwaway Rust probe read its `tables.toml` and wrote
DDL with each table's key as PRIMARY KEY and each declared reference as FOREIGN KEY.

- **78 foreign keys came out**, all derived from the declaration and none guessed. A reference to several
  tables gives one key per table.
- **30 of them point at an `id` that is unique only within a project.** Those tables are keyed by
  `(project, id)`, and tad names such a row by its `id`.
- **What no viewer can show:** id lists kept comma-separated in one text field, such as `sources`,
  `blocked_by` and `hardware`. No SQL key can describe them.

The same DDL also fills a `.sqlite` (with the foreign keys) and a `.duckdb` (primary keys only), both from
`data/`. The files are served at http://127.0.0.1:8800/.

**Running until Sat 2026-12-19 20:00 CET.**

- Systemd user timer: `tad-viewer-trial-stop.timer`. It is persistent, so it still fires after a reboot.
- Stop everything now: `sh ~/.local/share/tad-viewer-trial/stop.sh`.
- Folder: `~/.local/share/tad-viewer-trial/` (feed, probe, per-tool copies, desktop apps).
- The containers restart after a reboot until the timer stops them.

★ = selected for the author's comparison.

| Tool | URL / how to open | What it shows | Licence (free / paid) | Kind | DuckDB | Telemetry | Status |
|---|---|---|---|---|---|---|---|
| ★ **DbGate** 7.3.7 | http://127.0.0.1:8805/ | Two connections preset: linux-phone-oco (SQLite) and (DuckDB). Data grid with editing, SQL editor, export. ER diagram: right-click a connection, **Show diagram**, then add tables. | GPL-3.0 community; Premium is paid | Server (Node) + browser UI | Yes, native | Asks on first use; answer **No, thanks** | Running |
| ★ **Liam ERD** (cli 0.7.24) | http://127.0.0.1:8803/ | The whole diagram, every relation drawn and laid out, no clicks. Pan, zoom, drag, highlight a table's relations. No data, no query. | Apache-2.0, all free | Static site (React Flow), built once from the DDL | No (reads DDL) | None seen | Running |
| ★ **Azimutt** (image `:main`, digest `ecb0ca8b…`) | http://127.0.0.1:8804/create?sql=http%3A%2F%2F127.0.0.1%3A8800%2Fbase.postgres.sql&name=linux-phone-oco&storage=local | Builds the project from the DDL at that URL, no account. Click **Show all tables (44)** or **Show only main tables (30)**. Then search, follow relations in and out, layouts, notes, colours. No data. | MIT; paid plans on azimutt.app | Elm in the browser + Elixir server + Postgres | No (reads DDL) | Records events on its own local server only; PostHog etc. off unless set | Running. In my hidden test browser the canvas stayed empty after "show all"; not checked on a visible screen |
| ★ **QoreDB** 0.1.42 | Its own window (AppImage, extracted in `~/.local/share/tad-viewer-trial/qoredb/`). Connect: New connection → DuckDB → file `~/.local/share/tad-viewer-trial/qoredb/base.duckdb` (or SQLite → `base.sqlite`). | Free core: connections, data grid, filters, small bulk edit, SQL editor, visual DDL editor (sees foreign keys), export, DuckDB federation. The **ER diagram is Pro**, as are data diff, time travel and replay. | Apache-2.0 core; Pro add-ons BUSL-1.1, paid | Desktop (Rust + Tauri) | Yes | None shipped; one GitHub update check after onboarding, can be switched off | Started as user unit `tad-viewer-trial-qoredb` |
| **DBeaver Community** 26.3.0 | Its own window: `~/.local/share/tad-viewer-trial/dbeaver/dbeaver/dbeaver` (not started; the command is below). Connect: New connection → DuckDB or SQLite → the file in `~/.local/share/tad-viewer-trial/qoredb/`. | Classic "pgAdmin-like" manager. **ER diagrams free** (per database or per table, layout saved in the project). Data editor, SQL editor, schema editor, export. | Apache-2.0 community; commercial editions paid | Desktop (Java/Eclipse) | Yes (JDBC driver, downloaded from Maven on first connect) | Not checked yet; refuse any usage-statistics prompt | Unpacked, ready |
| **ChartDB** 1.21.0 | http://127.0.0.1:8801/ | Diagram editor on React Flow: drag, save layout, edit, export DDL/DBML. Import by hand: PostgreSQL → Continue → import SQL → paste `base.postgres.sql` from :8800. No data. | AGPL-3.0; ChartDB Cloud paid | Browser-only (diagram kept in the browser) | No | Off (`DISABLE_ANALYTICS=true`) | Running |
| **drawDB** 1.9.0 | http://127.0.0.1:8802/editor | ER editor on its own canvas: drag, notes, areas, export SQL/DBML/image. Import by hand: PostgreSQL → File → Import from source → `base.postgres.sql`. No data. | AGPL-3.0, free | Browser-only | No | Page asks Vercel insights from its own local host only | Running |
| **WhoDB** 0.142.0 | http://127.0.0.1:8806/ : pick profile `linux-phone-oco-sqlite` or `-duckdb`, then Login (a local connect, not an account) | Tables, data grid with editing, SQL scratchpad, a **Graph** of the tables you tick and their links (React Flow), optional AI chat. | Apache-2.0 community; paid editions | Server (Go) + browser UI | Yes | On by default (usage, session replay → PostHog). Blocked in the container; in the browser click **Turn off** once | Running |
| **DuckDB UI** (ui extension, DuckDB 1.5.5) | http://localhost:8807/ (localhost, not 127.0.0.1) | SQL notebooks over `base.duckdb`, attached databases, column summaries. No diagram. | MIT extension; UI assets served by MotherDuck (ui.duckdb.org) | Native DuckDB server | Native | The DuckDB process fetches the UI from ui.duckdb.org | Running |
| **tad view** (ours, tad 0.18.0) | http://127.0.0.1:8808/ | The base's files as they are: 44 tables, 25 named queries, rows, links along declared references, free SQL in DuckDB-Wasm. No diagram (no diagram tab of our own until we have seen what the world offers). | 0BSD | Static folder, DuckDB-Wasm | Native (Wasm) | None | Running |
| CloudBeaver Community | — | DBeaver's web edition: data, SQL. | Apache-2.0; Enterprise paid | Server (Java) + browser | Listed in its connectors | — | Not run: its first start requires creating a local admin account, which this trial does not do. DBeaver desktop covers it. |
| Beekeeper Studio 6.3.5 | — | Polished SQL editor and data grid. | GPLv3 community + paid features (source-available) | Desktop (Electron) | **Paid editions only** | — | Not run: DuckDB is paid only, and no ER diagram is listed |
| Outerbase Studio 0.10.2 | — | Browser GUI for SQLite/LibSQL: grid, SQL, schema editing. | AGPL-3.0 | Next.js app | No | — | Not run: no image, last release 2025-03, a source build; DbGate and WhoDB cover it |
| SQL Schema Visualizer (sqlhabit) | — | A React Flow schema diagram. | MIT | Static React app | No | — | Not run: the schema is written in its own JS config files, so it is a demo kit, not a tool that reads DDL |
| Datasette Lite | — | Rich table, row and foreign-key browsing. | Apache-2.0 | Python in Pyodide (Wasm) | No | — | Ruled out: Python |
| pgAdmin | — | ER diagram tool, query, admin. | PostgreSQL licence | Python server | No (PostgreSQL only) | — | Ruled out: Python, and PostgreSQL only |
| sql.js-httpvfs / SQLite Wasm / Turso in the browser | — | Engines, not viewers. | various | Wasm | No | — | Considered as engines for tad view (research tad-web-viewer); not viewers |
| DoltHub / Flat Data | — | Hosted data viewers. | — | Hosted | No | — | Ruled out: tied to their own host |

## Starting the desktop apps again

```bash
systemd-run --user --unit tad-viewer-trial-qoredb ~/.local/share/tad-viewer-trial/qoredb/squashfs-root/AppRun
```

```bash
systemd-run --user --unit tad-viewer-trial-dbeaver ~/.local/share/tad-viewer-trial/dbeaver/dbeaver/dbeaver
```

The record is research `graphical-db-viewers` in tad-engine's base.
