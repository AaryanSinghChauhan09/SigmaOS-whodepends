# STATUS — SigmaOS-whodepends

## Current state

- **Working:** yes — faithful port of devscripts `whodepends` (56-line
  bash glue script over `apt-cache` + sed/awk/sort).
- **Verified:** differential suite green vs reference with stubbed
  `apt-cache` — binary mode, `-s`/`--source` mode, flag-only, mixed
  args, `--`, missing packages, multi-package runs, junk-token edge
  cases all byte-identical (modulo `$0` basename and the reference
  source tree's `###VERSION###` placeholder).
- **Tests:** 7 AAA integration tests green (`cargo test`).
- **Gates:** `cargo build`, `cargo test`, `cargo clippy -D warnings`,
  `cargo fmt --check` all clean.

## Contract

- `provides`: `whodepends`, `sigmaos-whodepends`
- `depends_on`: `apt-cache` at runtime (same delegation model as the
  reference); coreutils `sort`/`awk`/`sed` for aggregation

## Known limitations

- Aggregation delegates to real `sort`/`awk`/`sed` on `PATH` to preserve
  exact pipeline ordering semantics; without them the per-package
  maintainer lines are silently skipped (mirroring pipeline behaviour).
- argv must be UTF-8 (`std::env::args`); non-UTF-8 args are not
  supported — same limitation as most fleet CLI ports.

## Next steps

- None planned; component is complete for its scope.

<!-- sigmaos-whats-next:begin -->

## What's next

- **Declared maturity:** `Implemented`
- **Next milestone:** none
- **Test evidence:** cargo test
- Declared next milestone: none
- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

<!-- sigmaos-whats-next:end -->
