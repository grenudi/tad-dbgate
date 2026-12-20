# tad-dbgate

Open any [tad](https://github.com/creation-guidelines/tad-engine) base in [DbGate](https://github.com/dbgate/dbgate):
tables, data, SQL, editing, and an ER diagram of the relations its declaration holds. It runs locally, bound to
127.0.0.1, with usage reporting off.

- [guide.md](guide.md): how to open a project's base, step by step, shown on linux-phone-oco.
- [findings.md](findings.md): why DbGate, and what a diagram can and cannot show.
- [candidates.md](candidates.md): every viewer considered.
- `bin/dbgate.sh start FILE` / `stop`: DbGate, pinned by digest, on one exported file.
- `bin/osctrl-dbgate.sh install now` / `remove now`: osctrl's PostgreSQL in DbGate, read-only, without Docker, as
  the user service `osctrl-dbgate` on http://127.0.0.1:8811/ - DbGate's npm build pinned by
  [native/package-lock.json](native/package-lock.json).

This repository keeps DbGate outside tad: tad exports a base with its keys, and this repository holds the rest.
DbGate is GPL-3.0 and runs as a program of its own; none of its code is here. This repository is 0BSD.
