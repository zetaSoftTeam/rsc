//! The window as a whole: its English and its words, and a glyph for every character it shows.

use super::*;

/// The Rust files under `folder`, at any depth.
fn sources(folder: &std::path::Path, found: &mut Vec<std::path::PathBuf>) {
    for entry in std::fs::read_dir(folder).unwrap_or_else(|error| panic!("{}: {error}", folder.display())) {
        let path = entry.expect("an entry").path();
        if path.is_dir() {
            sources(&path, found);
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            found.push(path);
        }
    }
}

#[test]
fn the_window_speaks_english_when_asked() {
    let fake = FakePorts::with(&["COM7"]);
    let mut settings = on("COM7");
    settings.language = Language::English;
    let mut harness = harness(&fake, settings, "english");
    harness.run();
    harness.get_by_label("Connect");
    harness.get_by_label("Send");
    i18n::set_english(false);
}

/// The string literal that begins at `at` (its opening quote), read as the compiler reads it, and
/// where it ends; `None` where `at` holds no literal.
fn literal(source: &[char], at: usize) -> Option<(String, usize)> {
    if source.get(at) != Some(&'"') {
        return None;
    }
    let mut text = String::new();
    let mut i = at + 1;
    while let Some(&c) = source.get(i) {
        match c {
            '"' => return Some((text, i + 1)),
            '\\' => {
                i += 1;
                match *source.get(i)? {
                    // A line ended by a backslash goes on after the next line's indent.
                    '\n' => {
                        while source.get(i + 1).is_some_and(|c| c.is_whitespace()) {
                            i += 1;
                        }
                    }
                    'n' => text.push('\n'),
                    't' => text.push('\t'),
                    other => text.push(other),
                }
            }
            _ => text.push(c),
        }
        i += 1;
    }
    None
}

/// The English of every `t!` and `tr!` of `source`, with its line.
fn english_texts(source: &str) -> Vec<(usize, String)> {
    let chars: Vec<char> = source.chars().collect();
    let skip = |mut i: usize, also: char| {
        while chars.get(i).is_some_and(|&c| c.is_whitespace() || c == also) {
            i += 1;
        }
        i
    };
    let mut found = Vec::new();
    for i in 0..chars.len() {
        let call = if chars[i..].starts_with(&['t', '!', '(']) {
            i + 3
        } else if chars[i..].starts_with(&['t', 'r', '!', '(']) {
            i + 4
        } else {
            continue;
        };
        // `t!(` is also the end of `assert!(`.
        if i > 0 && (chars[i - 1].is_alphanumeric() || chars[i - 1] == '_') {
            continue;
        }
        let Some((_, end)) = literal(&chars, skip(call, ' ')) else { continue };
        if let Some((english, _)) = literal(&chars, skip(end, ',')) {
            found.push((chars[..i].iter().filter(|&&c| c == '\n').count() + 1, english));
        }
    }
    found
}

/// One name for each notion of the window, in English as in French: the log, the plot and its
/// readings, the upper and the lower chart, the verbs of the buttons. The French stays as it is; the
/// names in the code and the keys of the settings file too.
#[test]
fn the_english_texts_keep_to_the_glossary() {
    // A word that is no longer said, anywhere, and the word said instead.
    const WORDS: [(&str, &str); 7] = [
        ("journal", "log"),
        ("journals", "logs"),
        ("measure", "reading"),
        ("measures", "readings"),
        ("card", "profile"),
        ("came", "arrived"),
        ("comes", "arrives"),
    ];
    // A whole text that is no longer said.
    const TEXTS: [(&str, &str); 6] = [
        ("Curves", "Plot"),
        ("Look", "Appearance"),
        ("Find", "Search"),
        ("Change", "Edit"),
        ("Above", "Upper"),
        ("Below", "Lower"),
    ];
    // The panel under the console called by its series' name, the two charts by a place, the verbs
    // of the buttons, the settings said retained rather than saved.
    const PHRASES: [(&str, &str); 24] = [
        ("show the curves", "show the plot"),
        ("export the curves", "export the readings"),
        ("clear the curves", "clear the plot"),
        ("height of the curves", "height of the plot"),
        ("and the curves", "and the plot"),
        ("in the curves", "in the plot"),
        ("the curves'", "the plot's"),
        ("the curves,", "the plot,"),
        ("curves exported", "readings exported"),
        ("above or below", "upper or lower"),
        ("chart above", "upper chart"),
        ("chart below", "lower chart"),
        ("curves below", "lower chart"),
        ("back above", "back in the upper chart"),
        ("make the profile", "create the profile"),
        ("make and choose", "create and choose"),
        ("or change it", "or edit it"),
        ("you are changing", "you are editing"),
        ("to be changed next", "to be edited next"),
        ("link to log change", "link to log edit"),
        ("change in the settings", "edit in the settings"),
        ("find a component", "search for a component"),
        ("already kept", "already saved"),
        ("· kept in", "· saved in"),
    ];
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    sources(&root, &mut files);
    // The window's texts, not its tests'.
    files.retain(|path| !path.components().any(|part| part.as_os_str() == "tests" || part.as_os_str() == "tests.rs"));
    let mut texts = Vec::new();
    for path in &files {
        let source = std::fs::read_to_string(path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
        let at = path.strip_prefix(&root).expect("under src").display().to_string();
        texts.extend(english_texts(&source).into_iter().map(|(line, text)| (format!("{at}:{line}"), text)));
    }
    // The texts are read: more than 400 of them, a line continued and a quote escaped among them.
    assert!(texts.len() > 400, "{} texts read", texts.len());
    assert!(texts.iter().any(|(_, text)| text == "Connect"));
    assert!(texts.iter().any(|(_, text)| text.contains("Ctrl+C: copies the selection, else interrupts")));
    assert!(texts.iter().any(|(_, text)| text.contains("\"Duplicate\"")));
    let mut wrong = Vec::new();
    for (at, text) in &texts {
        let lower = text.to_lowercase();
        let words: Vec<&str> = lower.split(|c: char| !c.is_alphanumeric()).collect();
        for (retired, instead) in WORDS {
            if words.contains(&retired) {
                wrong.push(format!("{at}: \"{retired}\" in \"{text}\": say \"{instead}\""));
            }
        }
        for (retired, instead) in TEXTS {
            if text == retired {
                wrong.push(format!("{at}: \"{text}\": say \"{instead}\""));
            }
        }
        for (retired, instead) in PHRASES {
            if lower.contains(retired) {
                wrong.push(format!("{at}: \"{retired}\" in \"{text}\": say \"{instead}\""));
            }
        }
    }
    assert!(wrong.is_empty(), "{} texts off the glossary:\n{}", wrong.len(), wrong.join("\n"));
}

/// Read in the fonts' own tables: egui's `has_glyph` says no for every character of a font that
/// also holds the replacement character.
#[test]
fn every_character_of_the_window_has_its_glyph() {
    use ab_glyph::Font;
    // Every character beyond ASCII written in the sources, French texts included: the window's, its
    // tests', and the other files whose texts it shows (the ports, what a profile changes, the
    // sending, the licences), read as they are, so that no file is forgotten (the curves' were, until
    // 19/11/2026). Not the terminal's (`terminal/`): its set of lines and corners has its own test, in
    // the console's font, ten of them drawn as another character.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    sources(&root, &mut files);
    let text: std::collections::BTreeSet<char> = files
        .iter()
        .filter(|path| !path.starts_with(root.join("terminal")))
        .flat_map(|path| std::fs::read_to_string(path).unwrap_or_else(|error| panic!("{}: {error}", path.display())).chars().collect::<Vec<char>>())
        .filter(|c| !c.is_ascii())
        .collect();
    assert!(text.contains(&'é') && text.contains(&'«'), "the French texts are read");
    let fonts = egui::FontDefinitions::default();
    let faces = |family: egui::FontFamily| -> Vec<ab_glyph::FontRef<'_>> {
        fonts.families[&family].iter().map(|name| ab_glyph::FontRef::try_from_slice_and_index(&fonts.font_data[name].font, fonts.font_data[name].index).expect(name)).collect()
    };
    let has = |face: &ab_glyph::FontRef<'_>, c: char| face.glyph_id(c).0 != 0;
    // The window's text: any font of its family.
    let proportional = faces(egui::FontFamily::Proportional);
    let missing: String = text.iter().filter(|&&c| !proportional.iter().any(|face| has(face, c))).collect();
    assert!(missing.is_empty(), "the window's text lacks {missing}");
    // The console's: its first font, so that every character is as wide as the others.
    let monospace = faces(egui::FontFamily::Monospace);
    let missing: String = text.iter().filter(|&&c| !has(&monospace[0], c)).collect();
    assert!(missing.is_empty(), "the console lacks {missing}");
    // The check fails where it must: a kanji is in none of them.
    assert!(!has(&monospace[0], '\u{6817}') && !proportional.iter().take(1).any(|face| has(face, '\u{6817}')));
}
