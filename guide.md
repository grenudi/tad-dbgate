# Opening a tad base in DbGate

Any tad base works: a repository with `tables.toml` and `data/`. The steps below use linux-phone-oco's docs base. The
base is only read; everything made goes into a folder of your choosing (here `~/tad-dbgate-out`).

You need Docker, DuckDB's command line (`duckdb`, or the one `tad engine` installs), `sqlite3`, and
[rust-script](https://rust-script.org) for the probe.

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

## 2. Derive the keys and the files

Until `tad export` is released, `probe/schema.rs` reads the declaration and writes:

- the DDL with primary and foreign keys;
- the scripts that fill a `.duckdb` and a `.sqlite` from `data/`.

```bash
rust-script probe/schema.rs ~/tad-dbgate-out/base/tables.toml ~/tad-dbgate-out/base/data ~/tad-dbgate-out/out
```

On linux-phone-oco it says: `44 tables, 32 declared references, 78 foreign keys (30 to an id that is part of a key),
0 skipped`. `out/relations.txt` lists each one.

**The `.sqlite`**, with the foreign keys: the one DbGate's diagram draws relations from. SQLite refuses a foreign key
to a column that is not unique while foreign keys are on, which is the case for those 30 keys. So the rows go first
into a copy without keys, then across with foreign keys off:

```bash
cd ~/tad-dbgate-out/out
```

```bash
sqlite3 base-nofk.sqlite < base.sqlite-nofk.sql
```

```bash
duckdb -c "INSTALL sqlite; LOAD sqlite; ATTACH 'base-nofk.sqlite' AS s (TYPE sqlite); $(cat sqlite-fill.duckdb.sql)"
```

```bash
sqlite3 base.sqlite < base.sqlite.sql && sqlite3 base.sqlite < sqlite-copy.sql && rm base-nofk.sqlite
```

**The `.duckdb`**, primary keys only (DuckDB would enforce the foreign keys): for DuckDB's SQL.

```bash
duckdb base.duckdb < duckdb-file.sql
```

Once tad releases `tad export`, these steps become one command per file (backlog `guide-uses-tad-export`).

## 3. Start DbGate on it

From this repository:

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
