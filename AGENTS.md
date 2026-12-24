# AGENTS.md — SigmaOS-whodepends

## Build & Test

```sh
cargo build
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

## Rules

- Single `main` branch; tests follow AAA pattern.
- No unsafe code (`#![forbid(unsafe_code)]` spirit — none used).
- No hardcoded secrets — env vars or secret manager only.
- GPL-3.0-or-later. SigmaOS identity only; no upstream project references.
- Docs live in the GitHub Wiki; keep `docs/` minimal staging content.
- Fidelity contract: byte-identical output/exit codes vs the reference
  devscripts implementation, including stderr diagnostics and quirks.
- Component manifest: `COMPONENT.toml`. Interconnect: `tools-sigmaos.sh`.

## Component notes

- `whodepends`-compatible dependent-maintainer reporter: parses
  `apt-cache showpkg` `Reverse Depends:` sections (with the reference's
  comma-truncation and whitespace quirks), then aggregates
  `apt-cache show`/`showsrc` maintainer lines through a
  `sort -u | awk -F'>'` pipeline replicated via real tool delegation.
- `-s`/`--source` selects the `showsrc` path; `--` is not special-cased
  (matches reference option loop).
