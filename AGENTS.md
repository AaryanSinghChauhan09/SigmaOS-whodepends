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

## Repository Skill

- Read `.agents/skills/sigmaos-whodepends-maintenance/SKILL.md` before changing code, tests, manifests, or documentation.
- Also load `~/.agents/skills/sigmaos-universal-component-maintenance/SKILL.md` (universal rules for all SigmaOS repos).
- Also load `~/.agents/skills/sigmaos-engineering-principles-extended/SKILL.md` (domain-specific rules).
- Also load `.agents/skills/sigmaos-debian-mint-parity/SKILL.md`, `.agents/skills/sigmaos-testing-and-verification/SKILL.md`, and `.agents/skills/sigmaos-docs-wiki-and-security/SKILL.md`.
