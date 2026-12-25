# Contributing to RSC

The rules of RSC's code, for anyone who changes it. How RSC is built, tested and released is in [docs/development.md](docs/development.md).

## Before a commit

- `bash scripts/verify.sh` says PASS. It prints one line per check, PASS, FAIL or NOT RUN: a NOT RUN says which tool is missing, and is not a PASS. The CI runs the same gate on Windows, macOS and Linux. `--search-only` runs the checks that build nothing, in a few seconds.
- Each behaviour comes with its test, in the same commit; each fix, with a test that fails on the code before it, and with the mutation that puts the fault back in `tests/mutations.toml`, when one exact text can.
- A test is never weakened to pass: no expected value changed, no test removed, ignored or skipped, no mutation removed. A test that looks wrong is reported, not edited.
- The code is written as its formatter writes it: `cargo fmt` for Rust; for the scripts and the Arduino program, the options `scripts/verify.sh` gives to ruff, shfmt, PSScriptAnalyzer and clang-format.
- No warning: those of rustc, clippy, ruff, shellcheck, PSScriptAnalyzer and clang-tidy are errors, and unsafe code is forbidden. An error thrown away on purpose says why: `#[expect(clippy::let_underscore_must_use, reason = "...")]`.

## Where code goes

- `src/ui` is the window; every other module knows nothing of it, and is tested without it. No module of `src/` depends on one that depends on it.
- No file passes 600 lines: new code goes in a new module, new tests in the file of their theme.
- Code needed twice is shared, not copied.
- `tests/ratchet.rs` holds these figures. One that goes down is lowered there in the same commit; raising one is a decision, said in its commit.
- Each text of the window is in French and in English (`t!`, `tr!`), and keeps to the vocabulary of `docs/development.md`.

## Not changed without a decision

Proposed first, with its reason; the commit says so.

- The gate and what it reads: `scripts/verify.sh`, `tests/ratchet.rs`, `.github/workflows`, `rustfmt.toml`, the `[lints]` of `Cargo.toml`.
- The dependencies: a package or a tool added, or changed in version. The licence record follows in the same commit (`tests/licences.rs`).
- The keys of the settings file: a file written by any earlier version is still read, and never lost.
- What goes over the network: one request, to GitHub, for the latest release.
- `LICENSE`, `SECURITY.md`, and the recordings of `tests/terminal`.

## What the gate does not check

- The real window and a real device: `scripts/window-check.ps1`, `scripts/device-check.ps1` and `tests/arduino.rs` run by hand. The tests drive the window without a screen, on ports played in memory.
- Whether the tests catch each mutation of `tests/mutations.toml`: they run by hand, before a release and after a change of the files they mutate. The gate only checks that each still applies.
- What a screen reader says, and the speed: the audit and the measurements run by hand.
- Linux arm64, which is built and not run.
- The PowerShell scripts are read, never run: they need Windows, and most of them a device.
- The Arduino program: no linter and no formatter reads it.
- Assumed of the machine: git, bash, perl, the Rust version of the CI, Python 3.11 or later, and ruff, shellcheck, shfmt, PowerShell, PSScriptAnalyzer, clang-tidy and clang-format, at the versions `scripts/verify.sh` names.

## Known defects

A defect known and not fixed is held by a test that asserts what the code does today and says so in its name; its fix changes that test, in a commit that says it. One that no test can hold is listed here:

- Under WSL without `libxkbcommon-x11`, RSC sometimes closes at its start: WSL's Wayland server crashes on the borders RSC draws (microsoft/wslg#1386).

## Text

- English for the code, the comments, the tests, the docs and the commits. No long dash, no invisible character, no path of a machine: the gate looks for them.
- A commit starts with its kind: `[FCT]` a feature, `[BUG]` or `[FIX]` a fix, `[QA]` tests, docs, dependencies and tools.
