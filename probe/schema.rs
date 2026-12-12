#!/usr/bin/env rust-script
//! A throwaway probe for the graphical-viewer trial: one tad declaration as DDL with its keys and declared
//! references (Postgres and SQLite), DBML, and the DuckDB scripts that fill a .duckdb and a .sqlite from data/.
//! Only declared references become foreign keys; nothing is guessed. A row of a table keyed by several columns
//! is named by its `id` (tad's rule), so a reference to one points at that column.
//!
//! ```cargo
//! [dependencies]
//! toml = "0.8"
//! serde = { version = "1", features = ["derive"] }
//! indexmap = { version = "2", features = ["serde"] }
//! ```
use indexmap::IndexMap;
use serde::Deserialize;
use std::fmt::Write as _;

#[derive(Deserialize)]
struct Declaration {
    tables: IndexMap<String, Table>,
    #[serde(default)]
    rules: Rules,
}
#[derive(Deserialize)]
struct Table {
    #[serde(default)]
    key: Vec<String>,
    fields: Vec<Field>,
}
#[derive(Deserialize)]
struct Field {
    name: String,
    #[serde(rename = "type")]
    ty: String,
    #[serde(default)]
    required: bool,
}
#[derive(Deserialize, Default)]
struct Rules {
    #[serde(default)]
    references: Vec<Reference>,
}
#[derive(Deserialize)]
struct Reference {
    field: String,
    to: Vec<String>,
}

#[derive(Clone, Copy, PartialEq)]
enum Dialect {
    Postgres,
    Sqlite,
    Duckdb,
}

fn sql_type(ty: &str, d: Dialect) -> &'static str {
    match (ty, d) {
        ("integer", Dialect::Sqlite) => "INTEGER",
        ("integer", _) => "BIGINT",
        ("number", Dialect::Sqlite) => "REAL",
        ("number", Dialect::Duckdb) => "DOUBLE",
        ("number", _) => "DOUBLE PRECISION",
        ("boolean", Dialect::Sqlite) => "INTEGER",
        ("boolean", _) => "BOOLEAN",
        ("date", Dialect::Sqlite) => "TEXT",
        ("date", _) => "DATE",
        ("datetime", Dialect::Sqlite) => "TEXT",
        ("datetime", _) => "TIMESTAMP",
        ("list", Dialect::Duckdb) => "VARCHAR[]",
        ("list", Dialect::Postgres) => "TEXT[]",
        (_, Dialect::Duckdb) => "VARCHAR",
        _ => "TEXT",
    }
}

fn q(s: &str) -> String {
    format!("\"{}\"", s.replace('"', "\"\""))
}

/// A foreign key: (table, field, target table, target column, whether the target column is the whole key).
type Fk = (String, String, String, String, bool);

fn foreign_keys(d: &Declaration, skipped: &mut Vec<String>) -> Vec<Fk> {
    let mut out = Vec::new();
    for r in &d.rules.references {
        let Some((table, field)) = r.field.split_once('.') else {
            skipped.push(format!("{}: not TABLE.FIELD", r.field));
            continue;
        };
        for to in &r.to {
            match d.tables.get(to) {
                Some(t) if t.key.len() == 1 => {
                    out.push((table.into(), field.into(), to.clone(), t.key[0].clone(), true))
                }
                Some(t) if t.fields.iter().any(|f| f.name == "id") => {
                    out.push((table.into(), field.into(), to.clone(), "id".into(), false))
                }
                Some(t) => skipped.push(format!("{} -> {to}: key {:?} and no id", r.field, t.key)),
                None => skipped.push(format!("{} -> {to}: no such table", r.field)),
            }
        }
    }
    out
}

fn ddl(d: &Declaration, dialect: Dialect, fks: &[Fk]) -> String {
    let mut s = String::new();
    for (name, t) in &d.tables {
        let mut lines: Vec<String> = t
            .fields
            .iter()
            .map(|f| {
                format!(
                    "  {} {}{}",
                    q(&f.name),
                    sql_type(&f.ty, dialect),
                    if f.required { " NOT NULL" } else { "" }
                )
            })
            .collect();
        if !t.key.is_empty() {
            lines.push(format!(
                "  PRIMARY KEY ({})",
                t.key.iter().map(|k| q(k)).collect::<Vec<_>>().join(", ")
            ));
        }
        if dialect != Dialect::Duckdb {
            for (_, field, to, key, _) in fks.iter().filter(|fk| &fk.0 == name) {
                lines.push(format!(
                    "  FOREIGN KEY ({}) REFERENCES {} ({})",
                    q(field),
                    q(to),
                    q(key)
                ));
            }
        }
        let _ = writeln!(s, "CREATE TABLE {} (\n{}\n);\n", q(name), lines.join(",\n"));
    }
    s
}

fn dbml(d: &Declaration, fks: &[Fk]) -> String {
    let mut s = String::new();
    for (name, t) in &d.tables {
        let _ = writeln!(s, "Table {name} {{");
        for f in &t.fields {
            let mut notes = Vec::new();
            if t.key.len() == 1 && t.key[0] == f.name {
                notes.push("pk");
            }
            if f.required {
                notes.push("not null");
            }
            let ty = sql_type(&f.ty, Dialect::Postgres)
                .to_lowercase()
                .replace(' ', "_");
            if notes.is_empty() {
                let _ = writeln!(s, "  {} {ty}", f.name);
            } else {
                let _ = writeln!(s, "  {} {ty} [{}]", f.name, notes.join(", "));
            }
        }
        if t.key.len() > 1 {
            let _ = writeln!(s, "  indexes {{\n    ({}) [pk]\n  }}", t.key.join(", "));
        }
        let _ = writeln!(s, "}}\n");
    }
    for (table, field, to, key, _) in fks {
        let _ = writeln!(s, "Ref: {table}.{field} > {to}.{key}");
    }
    s
}

/// INSERTs filled by load_script's read_json, into the tables of `schema` (a prefix such as "s.").
fn fill(d: &Declaration, data: &str, schema: &str) -> String {
    let mut s = String::new();
    for (name, t) in &d.tables {
        let file = format!("{data}/{name}.json");
        if !std::fs::metadata(&file).map(|m| m.len() > 0).unwrap_or(false) {
            continue;
        }
        let cols: Vec<String> = t
            .fields
            .iter()
            .map(|f| format!("'{}': '{}'", f.name, sql_type(&f.ty, Dialect::Duckdb)))
            .collect();
        let _ = writeln!(
            s,
            "INSERT INTO {schema}{} SELECT {} FROM read_json('{file}', format = 'newline_delimited', columns = {{{}}});",
            q(name),
            t.fields.iter().map(|f| q(&f.name)).collect::<Vec<_>>().join(", "),
            cols.join(", ")
        );
    }
    s
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let (tables, data, out) = (&args[1], &args[2], &args[3]);
    let d: Declaration = toml::from_str(&std::fs::read_to_string(tables).unwrap()).unwrap();
    let mut skipped = Vec::new();
    let fks = foreign_keys(&d, &mut skipped);
    let w = |f: &str, s: String| std::fs::write(format!("{out}/{f}"), s).unwrap();
    w("base.postgres.sql", ddl(&d, Dialect::Postgres, &fks));
    w("base.sqlite.sql", ddl(&d, Dialect::Sqlite, &fks));
    w("base.dbml", dbml(&d, &fks));
    w(
        "duckdb-file.sql",
        format!("{}{}", ddl(&d, Dialect::Duckdb, &fks), fill(&d, data, "")),
    );
    w("sqlite-fill.duckdb.sql", fill(&d, data, "s."));
    // SQLite refuses a foreign key to a column that is not unique once foreign keys are on (DuckDB's sqlite
    // writer turns them on): the rows go into a copy without foreign keys first, then across with them off.
    w("base.sqlite-nofk.sql", ddl(&d, Dialect::Sqlite, &[]));
    let mut copy = String::from("PRAGMA foreign_keys = OFF;\nATTACH 'base-nofk.sqlite' AS n;\n");
    for name in d.tables.keys() {
        let _ = writeln!(copy, "INSERT INTO main.{0} SELECT * FROM n.{0};", q(name));
    }
    w("sqlite-copy.sql", copy);
    let mut rel = String::new();
    for (t, f, to, k, whole) in &fks {
        let note = if *whole { "" } else { "  (id, unique within a project)" };
        let _ = writeln!(rel, "{t}.{f} -> {to}.{k}{note}");
    }
    for x in &skipped {
        let _ = writeln!(rel, "skipped: {x}");
    }
    w("relations.txt", rel);
    println!(
        "{} tables, {} declared references, {} foreign keys ({} to an id that is part of a key), {} skipped",
        d.tables.len(),
        d.rules.references.len(),
        fks.len(),
        fks.iter().filter(|f| !f.4).count(),
        skipped.len()
    );
}
