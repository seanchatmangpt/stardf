# code-alignment — stardf v26.11.17

Standing: PASS

## Identity
- Path: `/Users/sac/stardf`
- Branch at generation: main
- HEAD: e58a32b532376d0669b47ef8bfa036a1f434d456
- Tracked files: 12351
- Tracked docs markdown: 61

## Build manifests (tracked at the commit above)
- `Cargo.toml`
- `justfile`
- `ggen.toml`
- `CLAUDE.md`
- `AGENTS.md`
- `README.md`

## Top-level layout (tracked file counts)
- `.`: 12
- `.claude`: 6
- `authority`: 6
- `ci`: 1
- `corpora`: 33
- `crates`: 12146
- `docs`: 64
- `evidence`: 38
- `examples`: 1
- `queries`: 2
- `scripts`: 14
- `snapshots`: 1
- `templates`: 1
- `tests`: 5
- `tickets`: 3
- `vectors`: 17
- `workflows`: 1

## Prior doc waves
- `docs/jira/v26.10.31`
- `docs/jira/v26.11.1`
- `docs/jira/v26.11.16`

## Falsifiers
- Any tracked path above absent at HEAD, or a count differing from `git ls-files`.
- HEAD sha not equal to or an ancestor of the live HEAD.

## Acceptance
```bash
python3 ~/zcode-cli/scripts/docs_v261117.py validate /Users/sac/stardf
```
Expected: exit 0 and `PASS`.

## See Also
- `~/zcode-cli/scripts/docs_v261117.py`
