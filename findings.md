# Why DbGate

The author wanted a graphical way into a tad base: a diagram of the tables and their relations to look at, move and
tweak, plus the data and SQL, "like pgadmin". We tried the candidates locally on two real bases:

- grenudi/one-research: 52 tables, 90 keys;
- linux-phone-oco/docs: 44 tables, 78 keys.

The whole record, with every source, is in creation-guidelines/tad-engine, research `graphical-db-viewers`
([#150](https://github.com/creation-guidelines/tad-engine/pull/150),
[#154](https://github.com/creation-guidelines/tad-engine/pull/154)). Every tool considered, run or not, is in
[candidates.md](candidates.md).

## What the comparison found

| | Diagram with relations | Data and SQL | Edit | DuckDB | Kind | Licence |
|---|---|---|---|---|---|---|
| **DbGate** | yes, per database; tables added to it | yes | yes | yes | server + browser, or desktop | GPL-3.0 (Premium paid) |
| Liam ERD | the whole schema at once, best first sight | no | no | no | static site (React Flow) | Apache-2.0 |
| Azimutt | yes, explore by following relations | no | no | no | Elm + Elixir server + Postgres | MIT |
| QoreDB | Pro only (BUSL-1.1) | yes | yes | yes | desktop (Rust/Tauri) | Apache-2.0 core |
| DBeaver CE | yes, free | yes | yes | yes (downloaded driver) | desktop (Java) | Apache-2.0 |
| ChartDB, drawDB | yes, editors | no | schema only | no | browser-only | AGPL-3.0 |
| WhoDB | a graph of chosen tables | yes | yes | yes | Go server + browser | Apache-2.0; telemetry on by default |
| DuckDB UI | no | SQL notebooks | no | native | native DuckDB server | MIT extension, UI from MotherDuck |
| tad view | no (none of our own until we have seen the world's: the author) | yes, in DuckDB-Wasm | no | Wasm | static folder | 0BSD |

**DbGate**, which the author liked best after trying them, is the one tool that gives all of these at once, on a
`.sqlite` or a `.duckdb`:

- tables and data;
- SQL;
- editing;
- an ER diagram from the file's keys.

It runs as a local server, with connections preset by configuration and usage reporting switched off by it.

## Why outside tad

The author did not want a viewer inside every tad program (his turn 19), and tad keeps one concern: text as data,
checked and asked in SQL. So tad gets only one generic thing every viewer needs: `tad export duckdb|sqlite` with
the declaration's keys (built by tad-engine's owner). Everything about DbGate lives here.

## What a diagram can and cannot show

**The keys come from `tables.toml`, written by `tad export` (tad 0.19.0 and later):**

- **Primary keys:** each table's `key`.
- **Foreign keys:** each `[[rules.references]]`. A reference to several tables gives one key per table.
- **Keys of two columns:** where a table is keyed by `(project, id)`, tad names a row by its `id`, so the foreign
  key points at that `id`, which is unique only within a project.

**A `.duckdb` cannot hold the foreign keys.** DuckDB enforces them and refuses keys to several tables or to a
non-unique `id`. So DbGate's diagram draws relations from the **`.sqlite`**; use the `.duckdb` for DuckDB's SQL.

**No viewer can show a list of ids kept comma-separated in one field** (`sources`, `blocked_by`): no SQL key can
describe it.
