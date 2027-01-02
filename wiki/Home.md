# SigmaOS-whodepends

whodepends-compatible dependent-maintainer reporter (devscripts)

**Status:** Implemented · stability `beta` · rust · GPL-3.0-or-later

## Component Contract

- **Provides:** `whodepends`, `sigmaos-whodepends`
- **Depends on:** none declared
- **Test evidence:** `cargo test`
- **Next milestone:** none

## Overview

`whodepends`-compatible dependent-maintainer reporter for SigmaOS — a
faithful Rust port of the devscripts shell tool.

## What it does

For each package named on the command line, `whodepends` lists the
maintainers of packages that depend on it:

- `whodepends PKG...` — binary mode: runs `apt-cache showpkg PKG` to
  find `Reverse Depends:`, then `apt-cache show DEP` to collect each
  dependent's `Maintainer:` field.
- `whodepends -s PKG...` / `--source PKG...` — source mode: uses
  `apt-cache showsrc` / `show` on the dependents instead.
- Maintainer strings and package names are aggregated through the same
  `sort -u` + `awk -F'>'` pipeline as the reference, preserving its
  ordering and grouping quirks.

`--help` and `--version` are supported; an empty first argument or no
arguments prints usage and exits 1.

## Fidelity

Byte-identical observable behaviour vs the reference devscripts script,
verified by differential testing with a stubbed `apt-cache`: stdout,
stderr, and exit codes across binary mode, source mode (`-s`/`--source`),
flag-only invocation, mixed args, `--` handling, missing packages,
multi-package aggregation, and junk-token edge cases.

## Build & test

```sh
cargo build
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

## License

GPL-3.0-or-later. See `LICENSE`.

## See Also

- [Repository](https://github.com/AaryanSinghChauhan09/SigmaOS-whodepends)
- [README](../README.md) · [AGENTS](../AGENTS.md) · [COMPONENT.toml](../COMPONENT.toml)
- [SigmaOS Fleet Registry](https://github.com/AaryanSinghChauhan09/SigmaOS)
- [SigmaOS Documentation](https://github.com/AaryanSinghChauhan09/SigmaOS/wiki)
