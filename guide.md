# Opening a tad base in DbGate

Any tad base works: a repository with `tables.toml` and `data/`. The steps below use linux-phone-oco's docs base. The
base is only read; everything made goes into a folder of your choosing (here `~/tad-dbgate-out`).

You need Docker and [tad](https://github.com/creation-guidelines/tad-engine) 0.19.0 or later (`tad export`), with
its engine installed (`tad engine`).

## 1. Take the base as main has it

```bash
mkdir -p ~/tad-dbgate-out/base ~/tad-dbgate-out/out
```

```bash
git -C ~/Projects/linux-phone-oco/docs fetch origin
```

```bash
git -C ~/Projects/linux-phone-oco/docs archive origin/main tables.toml data | tar -x -C ~/tad-dbgate-out/base
```

## 2. Export it with its keys

`tad export` reads the declaration and writes the base into a file. It is run in the base:

```bash
cd ~/tad-dbgate-out/base
```

**The `.sqlite`** carries every declared key, foreign keys declared and not enforced. It is the file DbGate's diagram
draws relations from.

```bash
tad export sqlite ~/tad-dbgate-out/out/base.sqlite
```

On linux-phone-oco it says:

```
44 tables, 3488 rows, 43 primary keys, 78 foreign keys, declared and not enforced
(30 into an id unique only with the rest of its key)
```

The 30 are references to tables keyed by `(project, id)`: tad names such a row by its `id`.

**The `.duckdb`** carries primary keys only, since DuckDB would enforce the foreign keys. It is for DuckDB's SQL.

```bash
tad export duckdb ~/tad-dbgate-out/out/base.duckdb
```

A file is replaced only once the new one is whole; a stale journal or `.wal` beside it is removed.

## 3. Start DbGate on it

Back in this repository's folder:

```bash
bin/dbgate.sh start ~/tad-dbgate-out/out/base.sqlite
```

What `bin/dbgate.sh` does:

- runs DbGate 7.3.7, pinned by digest, on **http://127.0.0.1:8810/**, bound to this machine only;
- presets the file as one connection;
- turns usage reporting off (`USAGE_ANALYTICS=false`) and blocks its cloud hosts.

A port may be given after the file. `bin/dbgate.sh stop` stops it.

## 4. Look

```bash
firefox --new-tab http://127.0.0.1:8810/
```

1. Click the connection to see the tables and their data.
2. Open an SQL editor from the connection.
3. For the diagram: right-click the connection, choose **Show diagram**, and add tables to it. The relations come
   from the `.sqlite`'s foreign keys.
