# stardf

`stardf` is a Rust workspace described in its root manifest as a "PurRDF-native RDF/SPARQL
stack vendored over the stardf workspace, consuming the cgap columnar substrate"
(`Cargo.toml`, `[workspace.package] description`). It is a one-package port of the PurRDF
RDF 1.2 / SPARQL stack at upstream rev `0da05783` (`AGENTS.md`, "upstream vendored from";
`crates/PROVENANCE-entries.md`), straight-copied into a single workspace so that every
crate is an ordinary workspace member (`CLAUDE.md`, D15 "one-package rule"). The root
package `stardf` is `publish = false` and carries the workspace; the member crates do the
work (`Cargo.toml`, `[package]`). Everything is governed: exports by a frozen C ABI
surface, decisions by an operator register, and gate results by receipt files under
`evidence/` (`CLAUDE.md`, "Canonical authority").

Provenance note: the tree moved out of `seanchatmangpt/ggen-legacy` on 2026-10-31
(baseline commit `fe935f7`; `AGENTS.md`, "Authority and exact subject") and the former
`arrow/` sub-root was flattened into the repository root and `crates/arrow/` at commit
`e58a32b` (2026-11-16; `git show --stat e58a32b` shows the `{arrow/tests => tests}` and
`{arrow/vectors => vectors}` renames). Older docs and receipts that cite `arrow/...` or
`../docs/...` paths describe the pre-move layout.

## Workspace shape

- 54 workspace members under `crates/` (`git show HEAD:Cargo.toml | grep -c '^ *"crates/'`;
  a sed-windowed variant of the same grep over-counts by one commented-out `# "crates/hooks"`
  line); 63 crate directories on disk, the extras being non-member directories (the
  workspace declares no `exclude` list) (`git ls-tree -d --name-only HEAD crates/ | wc -l`).
- Workspace settings: version `26.11.1`, edition 2024, `rust-version = "1.98"`, license
  `MIT OR Apache-2.0 OR MulanPSL-2.0` (`Cargo.toml`, `[workspace.package]`).
- Upstream lineage per crate: `crates/PROVENANCE-entries.md` and the per-crate
  `VENDOR-PROVENANCE.md` / `PROVENANCE.md` files (git-archive sha256 receipts).
- Scope rule: the copied majority carries no parity courts and is compile-green at best;
  parity claims are scoped to the first-class targets below (`CLAUDE.md`, D16/D17).

First-class targets and where they live at HEAD:

| Target | Location | What it is (from the crate's own `lib.rs` doc) |
|---|---|---|
| arrow | `crates/columnar/src/arrow/stream.rs`, `crates/rdf-capi/src/arrow/` | `ArrowArrayStream` producer behind the frozen C ABI; header at `crates/rdf-capi/include/stardf_arrow.h` |
| columnar | `crates/columnar/` | byte-deterministic Parquet bridge over a fixed five-table schema |
| duckdb | `crates/scan-duckdb/` | in-process `stardf_scan(root, table)` DuckDB table function over the five-table profile |
| sql | `crates/sql/` | SQL-in-RDF AST, validation and deterministic compiler |
| n3 | `crates/n3/` | Notation3 parsing, reasoning and proofs over RDF 1.2 |

`crates/arrow/` at HEAD is the small CanonArrow egress header crate (`crates/arrow/src/lib.rs`:
a 128-byte wire header, explicitly not an Arrow IPC container). The C header and the
stream-producer C-ABI source that the previous README placed under `stardf-arrow-core` /
`stardf-arrow-capi` now sit under `crates/rdf-capi/` (`scripts/verify.py`: `DEFAULT_HEADER`
-> `crates/rdf-capi/include/stardf_arrow.h`, `DEFAULT_CAPI_SRC` -> `crates/rdf-capi/src/arrow`);
the Rust `ArrowArrayStream` producer itself is at `crates/columnar/src/arrow/stream.rs`.

## Getting started

Toolchain: floating `nightly` with `clippy`, `rustfmt`, and the `wasm32-unknown-unknown`
and `aarch64-unknown-linux-gnu` targets (`rust-toolchain.toml`). No nightly features are
used; MSRV is carried by `rust-version` in the manifests (`rust-toolchain.toml` comments).

Recipes defined in `justfile` at HEAD. Each maps to the workspace-wide cargo command of
the same name; the justfile header comment gives the expansion.

| Recipe | Purpose (from the `justfile`) |
|---|---|
| `just` | default target: list recipes |
| `just build` | debug build of all workspace members |
| `just check` | workspace check |
| `just test` | workspace test suite |
| `just clippy` | clippy with warnings denied |
| `just fmt` | rustfmt across the workspace |
| `just ci-all` | fmt + clippy + check + test (the default verify ladder) |
| `just columnar-oracle` | external DuckDB oracle, `scripts/check-columnar-oracle.sh` (loud exit-3 skip when duckdb is absent) |
| `just blake3-gate` | `scripts/verify_blake3_identity.sh` |
| `just rehome-court` | `scripts/verify_duckdb_rehome.sh` |
| `just header-freeze` | `scripts/verify_header_freeze.py` |

Known stale recipe: the `bench` recipe selects `-p stardf-arrow-bench`, but the bench crate
at HEAD is named `stardf-bench` (`crates/bench/Cargo.toml`), so it will not resolve the
package as written. This README does not claim any recipe has been run on the current tree.

## Gates, evidence and what is claimed

Standing vocabulary is fixed by `CLAUDE.md` and `evidence/README.md` law 5: report a
subsystem as `ALIVE`, `PARTIAL_ALIVE`, `UNKNOWN`, `BLOCKED`, `BUILD_BROKEN`, `UNSUPPORTED`
or `REFUSED`, defaulting to `UNKNOWN`; a gate that cannot exit 1 is VACUOUS and a skip is
loud. A subsystem is only ALIVE with real gate output in a receipt.

`evidence/` holds 38 files, 13 of them publish-ladder receipts stamped 2026-11-01/02
(`git ls-tree -r --name-only HEAD evidence/ | wc -l`; `... | grep -c publish_stardf-receipt`).
Receipt file names carry dates from 2026-10-31 to 2026-11-02 only; the one receipt without
a date in its name, `evidence/v26.11.1-manufacturing-receipt.json`, carries `"date":
"2026-10-31"` internally. So every receipt predates the 2026-11-16 flattening. The newest
publish receipt at HEAD names subject `de7c9f5`
(`evidence/publish_stardf-receipt-20261102T060446Z.json`), two commits before HEAD. None
was re-run on the current layout when this README was written, so this README restates no
pass counts; read `docs/RECEIPTS.md`, `docs/V26-11-1-VERDICT.md` and
`docs/V26-11-1-GAPS.md` for the 2026-10-31 / 11-01 campaign standing and treat it as
historical until a fresh ladder receipt lands.

Operator decisions D15-D21 as summarised in `CLAUDE.md` (full text in
`docs/OPERATOR-DECISIONS.md`):

| Decision | State | Substance |
|---|---|---|
| D15 one-package rule | DECIDED | every PurRDF crate is straight-copied into the single workspace; no carve |
| D16 80/20 | DECIDED | bulk copy first; parity only for arrow, duckdb, sql, n3 |
| D17 honest scope | DECIDED | the copied majority has no courts; compile-green at best |
| D18 ABI v2 | PENDING-OPERATOR | the revised 13-export surface is not adopted; the built surface is v1 |
| D19 frozen-duckdb pins | DECIDED | exact pins, registry-only |
| D20 publish closure | DECIDED, closure BLOCKED | `scripts/publish_stardf.py` ladder G1-G9 + R1, dry-run by default; live publish behind an operator double gate |
| D21 edition / MSRV | DECIDED | edition 2024, `rust-version` 1.98 |

CI: `ci/stardf-arrow-reconstitution.yml` triggers on `pull_request` and `push` to `main`
(lines 80-86), but its steps are named for the old layout ("Checkout exact ggen-legacy
subject", line 98; "Assert stardf/arrow subtree present", line 110). The previous README
recorded that no CI run was ever witnessed; nothing at HEAD shows one since.

## Constraint register

Carried from the previous README and re-anchored to HEAD paths; statuses are as recorded
there, not re-derived here except where a command is quoted.

- R1 license skew (PurRDF is MIT/Apache-2.0/MulanPSL conjunctive; cgap is P28-SIL) —
  recorded CLOSED. The register is in-tree at `authority/stardf/license-compat.json` and
  `authority/stardf/license-inventory.toml`; gate script `scripts/verify_stardf_licenses.py`.
  `CLAUDE.md` authority item 3 states the register is "now fully re-homed in-tree".
- R2 cross-allocator release — needs the cross-allocator court plus a mutant positive
  control that flips. Last witness per the previous README: `cross_allocator_court` 2/2
  (LANE-11) plus the G04 allocation-identity leg 3/3; `evidence/g04-falsifier-finalization-2026-10-31.json`
  carries the G04 falsifier ledger, not the cross-allocator court output itself.
- R3 borrowed-pointer lifetimes — UNKNOWN. No use-after-advance court exists on disk:
  `git grep -il 'use-after-advance' HEAD` hits only `README.md`, `docs/PRD.md`,
  `docs/jira/v26.10.31/04-falsifiers.md` and `evidence/g04-falsifier-finalization-2026-10-31.json`,
  no `.rs` file (`git grep -il 'use-after-advance' HEAD -- '*.rs'` -> no match).
- R4 64-byte alignment — the `repr(C, align(64))` declaration now lives at
  `crates/columnar/src/arrow/layout.rs:33` (`git grep -n 'align(64)' HEAD --
  crates/columnar/src/arrow/layout.rs`); the `stardf-arrow-core` path cited before is gone.

## Documents to read first

- `docs/README.md` — doc index with a status banner per file (CURRENT / SUPERSEDED / ...).
- `docs/jira/v26.10.31/14-definition-of-done.md` — operator spec of record (`AGENTS.md`).
- `docs/ABI-FREEZE.md` — frozen C ABI; v2 table is PENDING-OPERATOR (D18).
- `docs/OPERATOR-DECISIONS.md` — decision register D1-D21.
- `tickets/GL-STARDF-001.md` (ontology admission ticket) and
  `tickets/GL-STARDF-002-freeze-expansion.md` (DRAFT, pending operator ratification).
- `authority/stardf/stardf_contract.ttl` — authority contract snapshot.
- `docs/jira/v26.11.16/migration-plan.md`, `docs/jira/v26.11.17/code-alignment.md` —
  census docs from the move and flattening.
- `corpora/n3/` — N3 conformance corpus, 31 files
  (`git ls-tree -r --name-only HEAD | grep -c '^corpora/n3/'`).

## Repository status

All values below were read from `HEAD` of `/Users/sac/stardf` on 2026-12-19; the working
tree carries one untracked path (`adapters/`; `git status --porcelain` -> `?? adapters/`),
which no HEAD-blob count below reads. Commands are run from the repo root.

| Field | Value | How it was derived |
|---|---|---|
| As-of commit | `b04921a8cd` | `git rev-parse HEAD` (first 10 chars) |
| Branch | `main` | `git branch --show-current` |
| Remote | `https://github.com/seanchatmangpt/stardf.git` | `docs/jira/v26.11.16/migration-plan.md` |
| Primary language | Rust (`.rs`), 2,098,790 lines | `.rs` blob-line count, command below |
| Other code corpora | `.ttl` 49,274; `.mjs` 22,352; `.json` 151,367; `.md` 37,037 | same command |
| Active source lines | 2,098,790 `.rs` lines across 2,725 files | `.rs` command below |
| Tracked files | 12,353 | `git ls-tree -r --name-only HEAD \| wc -l` |
| Last commit | 2026-12-08T12:34:12-08:00 | `git log -1 --format='%cI %s'` (subject below) |
| Status | active | rule: a commit in the last 30 days |

Line-count command (run from the repo root; counts are `wc -l` over HEAD blob lines):

```sh
git ls-tree -r --name-only HEAD | grep '\.rs$' | while read f; do git show "HEAD:$f"; done | wc -l
# -> 2098790; per extension: .ttl 49274, .mjs 22352, .json 151367, .md 37037
```

Evidence for the status word: HEAD `b04921a8cd` is dated 2026-12-08, eleven days before this
restatement (2026-12-19); its subject is "README: restate what the repository is from its own
HEAD, and add a dated status section". The repository has 5 commits in total, all since the
2026-11-01 baseline (`git log --format=%h | wc -l`; `git log --format=%cI | tail -1` ->
2026-11-01T20:13:20-08:00), and the latest commit touches `README.md` only (173 insertions,
160 deletions; `git show --stat HEAD`). The one before it is the 2026-12-05 sweep commit
(`git rev-parse HEAD~1`); before that, the 2026-11-16 flattening snapshot `e58a32b`
(12,384 files changed, `git show --stat e58a32b`). "Active" describes commit recency
only: the receipts in `evidence/` predate the current layout, and no gate result on
this tree is claimed here.
