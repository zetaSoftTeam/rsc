//! The figures of the code that never get worse: the size of the files, the modules caught in a
//! cycle, the lines found twice. A figure that grew fails; so does one that went down without being
//! lowered here in the same commit, so that what was won is not spent again unnoticed. Raising one,
//! or a budget, is a decision of its own, said in the commit that does it.
//!
//! The files are those git lists, tracked, or new and not ignored, as they are on the disk.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs;
use std::path::PathBuf;
use std::process::Command;

/// The most lines of a file, of the code or of the tests: past it, new code goes in a new module.
const BUDGET: usize = 600;

/// The modules of `src/` that depend on each other in a cycle.
const IN_A_CYCLE: usize = 0;

/// The lines of the code, tests apart, in a block of `BLOCK` found again in another place.
const REPEATED: usize = 40;

/// The size of a block, in lines that carry logic.
const BLOCK: usize = 6;

/// A file of the repository, by its path from the root, with its text.
type File = (String, String);

/// The files of code of the repository, scripts included.
fn files() -> Vec<File> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    // A git hook hands on where its repository is: this one is read, whatever it says.
    let listed = Command::new("git")
        .args(["ls-files", "--cached", "--others", "--exclude-standard"])
        .current_dir(&root)
        .env_remove("GIT_DIR")
        .env_remove("GIT_INDEX_FILE")
        .env_remove("GIT_WORK_TREE")
        .output()
        .expect("git runs");
    assert!(listed.status.success(), "git ls-files: {}", String::from_utf8_lossy(&listed.stderr));
    let names: BTreeSet<String> = String::from_utf8(listed.stdout).expect("paths in UTF-8").lines().map(str::to_owned).collect();
    names
        .into_iter()
        .filter(|name| [".rs", ".ps1", ".sh", ".py", ".ino", ".h"].iter().any(|end| name.ends_with(end)) && root.join(name).is_file())
        .map(|name| {
            let text = fs::read_to_string(root.join(&name)).unwrap_or_else(|error| panic!("{name}: {error}"));
            (name, text)
        })
        .collect()
}

/// Whether a file holds tests: under a folder `tests`, or named so.
fn is_test(name: &str) -> bool {
    name.starts_with("tests/") || name.contains("/tests/") || name.ends_with("/tests.rs")
}

/// The files longer than `budget` lines.
fn too_long(files: &[File], budget: usize) -> Vec<String> {
    files
        .iter()
        .map(|(name, text)| (name, text.lines().count()))
        .filter(|(_, lines)| *lines > budget)
        .map(|(name, lines)| format!("{name}: {lines} lines, over {budget}"))
        .collect()
}

/// The top-level modules of `src/`, each with those its code names as `crate::module`. A comment
/// names nothing, nor do the tests: they may use any module.
fn dependencies(files: &[File]) -> BTreeMap<String, BTreeSet<String>> {
    let module = |name: &str| {
        name.strip_prefix("src/").and_then(|path| path.split(['/', '.']).next()).filter(|module| !["lib", "main"].contains(module)).map(str::to_owned)
    };
    let mut found: BTreeMap<String, BTreeSet<String>> = files.iter().filter_map(|(name, _)| Some((module(name)?, BTreeSet::new()))).collect();
    let known: BTreeSet<String> = found.keys().cloned().collect();
    for (name, text) in files.iter().filter(|(name, _)| !is_test(name)) {
        let Some(from) = module(name) else { continue };
        let code = text.split("\n#[cfg(test)]\nmod tests").next().unwrap_or_default();
        for line in code.lines().filter(|line| !line.trim_start().starts_with("//")) {
            for named in line.split("crate::").skip(1) {
                let to: String = named.chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_').collect();
                if to != from && known.contains(&to) {
                    found.get_mut(&from).expect("a module listed").insert(to);
                }
            }
        }
    }
    found
}

/// The modules each of which reaches itself again.
fn in_a_cycle(dependencies: &BTreeMap<String, BTreeSet<String>>) -> Vec<String> {
    let comes_back = |start: &String| {
        let (mut seen, mut next) = (BTreeSet::new(), vec![start]);
        while let Some(module) = next.pop() {
            for to in &dependencies[module] {
                if to == start {
                    return true;
                }
                if seen.insert(to) {
                    next.push(to);
                }
            }
        }
        false
    };
    dependencies.keys().filter(|module| comes_back(module)).cloned().collect()
}

/// The lines of a file that carry logic, their spaces folded: no blank line, comment, import, nor
/// brackets alone.
fn significant(name: &str, text: &str) -> Vec<String> {
    let comments: &[&str] = if name.ends_with(".rs") || name.ends_with(".ino") { &["//", "/*", "*"] } else { &["#"] };
    let imports = ["use ", "import ", "from ", "mod ", "#include"];
    text.lines()
        .map(|line| line.split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|line| !line.chars().all(|c| "{}()[];, ".contains(c)))
        .filter(|line| !comments.iter().chain(&imports).any(|start| line.starts_with(start)))
        .collect()
}

/// The lines in a block found again in another place, by file. Two blocks of one file that overlap
/// are one place: a run of equal lines is no copy of itself.
fn repeated(files: &[File]) -> BTreeMap<String, usize> {
    let lines: Vec<(&String, Vec<String>)> = files.iter().map(|(name, text)| (name, significant(name, text))).collect();
    let mut places: HashMap<&[String], Vec<(&String, usize)>> = HashMap::new();
    for (name, lines) in &lines {
        for (at, block) in lines.windows(BLOCK).enumerate() {
            places.entry(block).or_default().push((name, at));
        }
    }
    let mut caught: BTreeMap<String, BTreeSet<usize>> = BTreeMap::new();
    for found in places.values() {
        let (name, at) = found[0];
        if found.iter().any(|(other, place)| *other != name || *place >= at + BLOCK) {
            for (name, at) in found {
                caught.entry((*name).clone()).or_default().extend(*at..at + BLOCK);
            }
        }
    }
    caught.into_iter().map(|(name, lines)| (name, lines.len())).collect()
}

/// Today's figure against the one recorded, `what` telling where it comes from.
fn held(today: usize, recorded: usize, what: &str) -> Result<(), String> {
    match today.cmp(&recorded) {
        std::cmp::Ordering::Equal => Ok(()),
        std::cmp::Ordering::Greater => Err(format!("{today}, over {recorded}: {what}")),
        std::cmp::Ordering::Less => Err(format!("{today}, better than {recorded}: lower the figure in tests/ratchet.rs in this commit")),
    }
}

#[test]
fn no_file_goes_past_its_budget() {
    let files = files();
    assert!(files.iter().any(|(name, _)| name == "src/settings/mod.rs") && files.iter().any(|(name, _)| name == "build.sh"), "the code is read");
    let long = too_long(&files, BUDGET);
    assert!(long.is_empty(), "{}", long.join("\n"));
}

#[test]
fn the_modules_depend_downward() {
    let dependencies = dependencies(&files());
    assert!(dependencies["ui"].contains("settings"), "the dependencies are read: {dependencies:?}");
    let caught = in_a_cycle(&dependencies);
    held(caught.len(), IN_A_CYCLE, &format!("modules in a cycle, {}", caught.join(", "))).unwrap_or_else(|problem| panic!("{problem}"));
}

#[test]
fn no_more_lines_are_repeated() {
    let code: Vec<File> = files().into_iter().filter(|(name, _)| !is_test(name)).collect();
    let repeated = repeated(&code);
    held(repeated.values().sum(), REPEATED, &format!("lines repeated, {repeated:?}")).unwrap_or_else(|problem| panic!("{problem}"));
}

fn file(name: &str, text: &str) -> File {
    (name.to_owned(), text.to_owned())
}

/// Each measure on code spoilt on purpose: it does not pass for nothing.
#[test]
fn code_spoilt_on_purpose_is_found_out() {
    assert_eq!(too_long(&[file("src/a.rs", "x\nx\nx\n"), file("src/b.rs", "x\nx\n")], 2), ["src/a.rs: 3 lines, over 2"]);

    let cycle = [
        file("src/a.rs", "use crate::b::B;"),
        file("src/b/mod.rs", "fn f() { crate::c::g() }"),
        file("src/c.rs", "use crate::a;"),
        file("src/d.rs", "use crate::a;"),
    ];
    assert_eq!(in_a_cycle(&dependencies(&cycle)), ["a", "b", "c"]);
    // Neither a comment nor a test makes a dependency.
    let named_only = [
        file("src/a.rs", "use crate::b;"),
        file("src/b.rs", "// crate::a\n\n#[cfg(test)]\nmod tests {\n    use crate::a;\n}"),
        file("src/b/tests.rs", "use crate::a;"),
    ];
    assert_eq!(in_a_cycle(&dependencies(&named_only)), Vec::<String>::new());

    let block = "a();\nb();\nc();\n\n// a comment\nd();\ne();\nf();\n";
    let copied = [file("src/a.rs", block), file("src/b.rs", &format!("first();\n{}", block.replace('\n', "\n    ")))];
    assert_eq!(repeated(&copied), BTreeMap::from([("src/a.rs".to_owned(), 6), ("src/b.rs".to_owned(), 6)]));
    assert_eq!(repeated(&[file("src/a.rs", &"same();\n".repeat(8))]), BTreeMap::new());

    assert_eq!(held(3, 3, ""), Ok(()));
    assert!(held(4, 3, "").is_err() && held(2, 3, "").is_err(), "a figure is held both ways");
}
