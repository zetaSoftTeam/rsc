#!/usr/bin/env bash
# The gate, run before every commit and by the CI on each system: one line PASS, FAIL or NOT RUN per
# check, then the verdict. Exit code 0 when every check that could run passed, 1 when one failed, 2
# when the gate itself could not run.
#
#   bash scripts/verify.sh                 every check
#   bash scripts/verify.sh --search-only   those that build nothing, in a few seconds
#
# VERIFY_MUST names, between commas, the checks that may not be NOT RUN: the CI gives those whose
# tool it installs, so that a tool gone missing there shows.
#
# Each search runs beside a witness, a pattern that must be found in the same files: a search that
# finds nothing proves nothing until it is shown to read them. The output of each tool goes to
# build/verify/<check>.log. Bash 3.2 (macOS) and later, git and perl are needed.
set -u
root=$(cd "$(dirname "$0")/.." && pwd) || exit 2
cd "$root" || exit 2
# A git hook hands on where its repository is: the gate reads the one it stands in.
unset GIT_DIR GIT_INDEX_FILE GIT_WORK_TREE GIT_PREFIX

search_only=false
case "${1:-}" in
    "") ;;
    --search-only) search_only=true ;;
    *)
        echo "usage: bash scripts/verify.sh [--search-only]" >&2; exit 2
        ;;
esac
for tool in git perl; do
    command -v "$tool" >/dev/null || {
        echo "NOT RUN  $tool is needed"; exit 2
    }
done
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$HOME/.cache/rsc/target}"
logs="$root/build/verify"
mkdir -p "$logs" || exit 2

failed=0
line() { printf '%-8s %-21s %s\n' "$1" "$2" "$3"; }
pass() { line PASS "$1" "$2"; }
fail() {
    line FAIL "$1" "$2"
    failed=1
}
skip() {
    case ",${VERIFY_MUST:-}," in
        *",$1,"*) fail "$1" "must run here: $2" ;;
        *) line "NOT RUN" "$1" "$2" ;;
    esac
}

# The text files of the repository, tracked, or new and not ignored; the licences of others, the
# recordings of terminals and the package list of cargo apart.
files=()
rust_files=()
python_scripts=()
shell_scripts=()
powershell_scripts=()
arduino_programs=()
arduino_files=()
while IFS= read -r file; do
    [ -f "$file" ] || continue
    files+=("$file")
    case "$file" in
        *.rs) rust_files+=("$file") ;;
        *.py) python_scripts+=("$file") ;;
        *.sh) shell_scripts+=("$file") ;;
        *.ps1) powershell_scripts+=("$file") ;;
        *.ino) arduino_programs+=("$file") arduino_files+=("$file") ;;
        *.h) arduino_files+=("$file") ;;
    esac
done < <(git ls-files --cached --others --exclude-standard -- . ':!assets/licences' ':!assets/fonts' ':!LICENSE' ':!Cargo.lock' |
    grep -E '\.(rs|toml|md|yml|sh|ps1|py|ino|h|desktop)$|^\.git(ignore|attributes)$')
if [ "${#files[@]}" -eq 0 ]; then
    echo "NOT RUN  no file to search"; exit 2
fi

# matches <perl regex>: the lines of the files that match it, as file:line. The files are read as
# UTF-8; a pattern comes through the environment as bytes, and is decoded first.
matches() {
    RX="$1" perl -CSD -MEncode -ne 'BEGIN { my $s = Encode::decode("UTF-8", $ENV{RX}); $r = qr/$s/ } print "$ARGV:$.\n" if /$r/; close ARGV if eof' "${files[@]}"
}
# search <name> <regex> <regex of the witness>: no line matches the first, one at least the second.
search() {
    local found witness
    found=$(matches "$2")
    witness=$(matches "$3" | wc -l | tr -d ' ')
    if [ "$witness" -eq 0 ]; then
        fail "$1" "witness not found: the search reads nothing"
    elif [ -n "$found" ]; then
        fail "$1" "$(wc -l <<<"$found" | tr -d ' ') line(s): $(head -n 5 <<<"$found" | paste -sd ' ' -)"
    else
        pass "$1" "0 line in ${#files[@]} files, witness $witness"
    fi
}

# No long dash; the witness, an accented letter, shows that the files are read as UTF-8.
search "dashes" '[\x{2013}\x{2014}]' '\x{e9}'
# No invisible character that makes a text read otherwise than it says.
search "invisible characters" '[\x{200B}-\x{200D}\x{202A}-\x{202E}\x{2066}-\x{2069}\x{FEFF}]' '\x{e9}'
# No private key, no token of the usual services; the witness is this script.
search "secrets" '-----BEGIN [A-Z ]*PRIVATE KEY-----|ghp_[A-Za-z0-9]{20,}|glpat-[A-Za-z0-9_-]{20,}|sk-ant-[A-Za-z0-9_-]{20,}|xox[abprs]-[A-Za-z0-9-]{10,}' 'glpat-'
# No path of a machine.
search "machine paths" '/Users/[a-z]|[A-Za-z]:\\Users\\[a-z]|/home/[a-z][a-z0-9_-]+/' '\.\./'
# No mention of the tools that helped write the code; the brackets keep this line out of the search.
search "tool mentions" '(?i)\bc[l]aude\b|co-a[u]thored-by|a[n]thropic' 'zetaSoftTeam'
# LF line ends only.
search "line ends" '\r$' '.'

# lint <name> <log> <number of files> <version read> <version wanted> <command...>: a linter or a
# formatter, at the version named here: another may hold other rules. No setting of a folder above, any
# finding fails.
lint() {
    local name="$1" log="build/verify/$2.log" count="$3" version="$4" wanted="$5"
    shift 5
    if [ -z "$version" ]; then
        skip "$name" "$1 is not installed, the check reads $1 $wanted"
    elif [ "$version" != "$wanted" ]; then
        skip "$name" "$1 $version, the check reads $1 $wanted"
    elif [ "$count" -eq 0 ]; then
        fail "$name" "no file to read"
    elif "$@" >"$log" 2>&1; then
        pass "$name" "$1 $wanted on $count file(s), 0 finding"
    else
        fail "$name" "$1 $wanted: see $log"
    fi
}
ruff_version=0.17.8
shellcheck_version=0.12.0
shfmt_version=3.15.0
psscriptanalyzer_version=1.25.0
llvm_version=14.0.6
# ruff's default rules, with those against an error thrown away: a bare or a blind except, one that passes.
lint "python lint" python-lint "${#python_scripts[@]}" "$(ruff --version 2>/dev/null | sed 's/^ruff //')" "$ruff_version" \
    ruff check --isolated --no-cache --quiet --extend-select E722,BLE001,S110,S112 --output-format concise -- "${python_scripts[@]}"
lint "shell lint" shell-lint "${#shell_scripts[@]}" "$(shellcheck --version 2>/dev/null | sed -n 's/^version: //p')" "$shellcheck_version" \
    shellcheck --norc --format=gcc -- "${shell_scripts[@]}"

# The PowerShell scripts, read and never run: each finding on a line, then those not formatted. Left
# out: Write-Host, for scripts that speak to a person; names for each argument, and ShouldProcess, for
# their own small functions; a parameter unused, which a function that uses it does not clear.
# shellcheck disable=SC2016,SC2329 # the quoted variables are PowerShell's; run by lint
psscriptanalyzer() {
    RSC_CHECK="$1" RSC_VERSION="$psscriptanalyzer_version" RSC_FILES=$(printf '%s\n' "${powershell_scripts[@]}") pwsh -NoProfile -NonInteractive -Command '
        $ErrorActionPreference = "Stop"
        Import-Module PSScriptAnalyzer -RequiredVersion $env:RSC_VERSION
        $leftOut = "PSAvoidUsingWriteHost", "PSAvoidUsingPositionalParameters", "PSUseShouldProcessForStateChangingFunctions", "PSReviewUnusedParameter"
        $found = foreach ($file in $env:RSC_FILES -split "`n") {
            if ($env:RSC_CHECK -eq "lint") {
                Invoke-ScriptAnalyzer -Path $file -ExcludeRule $leftOut | ForEach-Object { "${file}:$($_.Line):$($_.Column): $($_.RuleName): $($_.Message)" }
            } else {
                $text = [IO.File]::ReadAllText((Resolve-Path $file).Path)
                if ((Invoke-Formatter -ScriptDefinition $text) -cne $text) { "${file}: not formatted" }
            }
        }
        $found
        if ($found) { exit 1 }'
}
# shellcheck disable=SC2016 # as above
psscriptanalyzer_found=$(pwsh -NoProfile -NonInteractive -Command 'Get-Module PSScriptAnalyzer -ListAvailable | ForEach-Object { "$($_.Version)" }' 2>/dev/null | tr -d '\r' | grep -xF "$psscriptanalyzer_version" | head -n 1)
lint "powershell lint" powershell-lint "${#powershell_scripts[@]}" "$psscriptanalyzer_found" "$psscriptanalyzer_version" \
    psscriptanalyzer lint
# The Arduino program, read for the board's processor (an int holds 16 bits) with the few functions of
# the core that tests/arduino/lint/Arduino.h declares: no Arduino tool is needed.
lint "arduino lint" arduino-lint "${#arduino_programs[@]}" "$(clang-tidy --version 2>/dev/null | sed -n 's/.*LLVM version \([0-9.]*\).*/\1/p')" "$llvm_version" \
    clang-tidy --quiet --config='{}' --warnings-as-errors='*' --header-filter='.*' \
    --checks='-*,clang-diagnostic-*,clang-analyzer-*,bugprone-*,cert-*,misc-*,performance-*' "${arduino_programs[@]}" -- \
    -x c++ -std=gnu++11 --target=avr -mmcu=atmega32u4 -ffreestanding -nostdinc -Wall -Wextra -Wno-avr-rtlib-linking-quirks \
    -include tests/arduino/lint/Arduino.h

# Each language as its formatter writes it: Rust from rustfmt.toml, with the Rust in use; the others by
# the options here. To format: cargo fmt; ruff format, shfmt -w and clang-format -i with the same options.
rustfmt_found=$(rustfmt --version 2>/dev/null | sed 's/^rustfmt //; s/ .*//')
# shellcheck disable=SC2329 # run by lint
rustfmt() { cargo fmt --check; }
lint "rust format" rust-format "${#rust_files[@]}" "$rustfmt_found" "$rustfmt_found" rustfmt
lint "python format" python-format "${#python_scripts[@]}" "$(ruff --version 2>/dev/null | sed 's/^ruff //')" "$ruff_version" \
    ruff format --isolated --no-cache --line-length 160 --diff -- "${python_scripts[@]}"
lint "shell format" shell-format "${#shell_scripts[@]}" "$(shfmt --version 2>/dev/null | sed 's/^v//')" "$shfmt_version" \
    shfmt -i 4 -ci -d -- "${shell_scripts[@]}"
lint "powershell format" powershell-format "${#powershell_scripts[@]}" "$psscriptanalyzer_found" "$psscriptanalyzer_version" \
    psscriptanalyzer format
arduino_style="{BasedOnStyle: LLVM, IndentWidth: 4, ColumnLimit: 160, IndentCaseLabels: true, BreakStringLiterals: false,
    AllowShortFunctionsOnASingleLine: Empty, AllowShortIfStatementsOnASingleLine: AllIfsAndElse, AllowShortLoopsOnASingleLine: true,
    AllowShortCaseLabelsOnASingleLine: true, AllowShortBlocksOnASingleLine: Empty}"
lint "arduino format" arduino-format "${#arduino_files[@]}" "$(clang-format --version 2>/dev/null | sed -n 's/.*clang-format version \([0-9.]*\).*/\1/p')" "$llvm_version" \
    clang-format --style="$arduino_style" --dry-run --Werror "${arduino_files[@]}"

# Each mutation of tests/mutations.toml still applies: its text is found once in its file, and changed.
if ! python3 -I -c 'import tomllib' 2>/dev/null; then
    skip "mutations" "python3 3.11 or later is not installed"
elif found=$(python3 -I - 2>&1 <<'END'
import pathlib, sys, tomllib
mutations = tomllib.loads(pathlib.Path("tests/mutations.toml").read_text(encoding="utf-8"))["mutation"]
lost = [m["id"] for m in mutations if m["old"] == m["new"] or pathlib.Path(m["file"]).read_text(encoding="utf-8").count(m["old"]) != 1]
print(f"no longer apply: {' '.join(lost)}" if lost else f"{len(mutations)} of {len(mutations)} apply")
sys.exit(bool(lost) or not mutations)
END
); then
    pass "mutations" "$found"
else
    fail "mutations" "$(tail -n 1 <<<"$found")"
fi

# cargo_check <name> <log> <arguments of cargo...>: warnings are errors, from Cargo.toml.
cargo_check() {
    local name="$1" log="$2"
    shift 2
    if "$search_only"; then
        skip "$name" "--search-only"
    elif ! command -v cargo >/dev/null; then
        skip "$name" "cargo is not installed"
    elif cargo "$@" >"$logs/$log.log" 2>&1; then
        # The tests run, when the command ran some: a suite that runs none is told.
        pass "$name" "cargo $*$(sed -n 's/^test result: ok\. \([0-9]*\) passed; 0 failed; \([0-9]*\) ignored.*/\1 \2/p' "$logs/$log.log" | awk '{ p += $1; i += $2 } END { if (NR) printf " · %d passed, %d ignored", p, i }')"
    else
        fail "$name" "cargo $*, see build/verify/$log.log"
    fi
}
cargo_check "clippy" clippy clippy --locked --all-targets
# The figures that never get worse: sizes, cycles, repeated lines (tests/ratchet.rs).
cargo_check "ratchet" ratchet test --locked --test ratchet
cargo_check "tests" tests test --locked --no-fail-fast

# The packages against the RustSec advisories, fetched at each run: a vulnerability fails the gate
# with no change of code, an unmaintained or a withdrawn package only warns. A job of its own in the CI.
if ! "$search_only" && ! command -v cargo-audit >/dev/null; then
    skip "advisories" "cargo-audit is not installed; the CI has a job for it"
else
    cargo_check "advisories" advisories audit
fi

if [ "$failed" -eq 0 ]; then
    echo "verdict  PASS"; exit 0
fi
echo "verdict  FAIL"
exit 1
