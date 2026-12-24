//! The file: settings back as saved, only what differs, a general profile written in full, no
//! file, an unreadable file set aside, one that cannot be copied.

use super::*;

#[test]
fn settings_come_back_as_saved() {
    let folder = test_folder("round-trip");
    let path = folder.join("deep").join("settings.json");
    let mut settings = with_device();
    settings.theme = Theme::Dark;
    settings.language = Language::English;
    settings.general.plot_prefix = "PLOT".into();
    settings.general.journal_folder = folder.join("journaux").display().to_string();
    settings.edit_tab_profile(0, |profile| {
        profile.baud_rate = 9600;
        profile.flow_control = FlowControl::Hardware;
        profile.line_ending = LineEnding::CrLf;
    });
    settings.add_tab();
    settings.save(&path).expect("saved");
    assert_eq!(Settings::load(&path), (settings, Loaded::Read));
    assert!(!beside(&path, "tmp").exists(), "nothing left beside the file");
    let text = fs::read_to_string(&path).unwrap();
    assert!(text.contains("\"language\": \"en\"") && text.contains("\"theme\": \"dark\""), "{text}");
    let own = &text[text.find("\"values\"").unwrap()..];
    assert!(
        own.contains("\"baud_rate\": 9600") && !own[..own.find('}').unwrap()].contains("font_size"),
        "a profile is written by what differs from the defaults: {own}"
    );
    fs::remove_dir_all(folder).expect("the test's folder removed");
}

#[test]
fn the_file_holds_only_what_differs_from_the_defaults() {
    let folder = test_folder("differences");
    let path = folder.join("settings.json");
    // Nothing changed: the general profile is written empty, but written, and read as this version's.
    Settings::default().save(&path).expect("saved");
    let value: serde_json::Value = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
    assert_eq!(value["general"], serde_json::json!({}), "{value}");
    assert!(value.get("theme").is_none() && value.get("language").is_none() && value.get("profiles").is_none() && value.get("devices").is_none(), "{value}");
    assert_eq!(Settings::load(&path), (Settings::default(), Loaded::Read));
    // A setting changed: it alone is written, and comes back.
    let mut settings = Settings::default();
    settings.general.font_size = 9.5;
    settings.save(&path).expect("saved");
    let value: serde_json::Value = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
    assert_eq!(value["general"], serde_json::json!({ "font_size": 9.5 }));
    assert_eq!(Settings::load(&path), (settings, Loaded::Read));
    fs::remove_dir_all(folder).expect("the test's folder removed");
}

#[test]
fn a_general_profile_written_in_full_reads_the_same() {
    // The general profile as the first files of the "equipments" form wrote it: every setting.
    let folder = test_folder("general-in-full");
    let path = folder.join("settings.json");
    let mut full = serde_json::to_value(Profile::default()).unwrap();
    full["baud_rate"] = serde_json::json!(9600);
    fs::write(&path, serde_json::json!({ "general": full, "tabs": [{ "port": "COM23" }], "active": 0, "theme": "system", "language": "fr" }).to_string())
        .unwrap();
    let (settings, loaded) = Settings::load(&path);
    assert_eq!(loaded, Loaded::Read);
    assert_eq!(settings.general, Profile { baud_rate: 9600, ..Profile::default() });
    // Written again: the difference only.
    settings.save(&path).expect("saved");
    let value: serde_json::Value = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
    assert_eq!(value["general"], serde_json::json!({ "baud_rate": 9600 }));
    fs::remove_dir_all(folder).expect("the test's folder removed");
}

#[test]
fn no_file_gives_the_defaults() {
    let folder = test_folder("fresh");
    assert_eq!(Settings::load(&folder.join("settings.json")), (Settings::default(), Loaded::Fresh));
    fs::remove_dir_all(folder).expect("the test's folder removed");
}

#[test]
fn an_unreadable_file_is_set_aside_not_lost() {
    let folder = test_folder("bad");
    let path = folder.join("settings.json");
    fs::write(&path, "{ not json").unwrap();
    let (settings, loaded) = Settings::load(&path);
    let kept = folder.join("settings.json.bad");
    assert_eq!(settings, Settings::default());
    assert_eq!(loaded, Loaded::SetAside(kept.clone()));
    assert_eq!(fs::read_to_string(kept).unwrap(), "{ not json");
    fs::remove_dir_all(folder).expect("the test's folder removed");
}

#[test]
fn a_second_unreadable_file_does_not_overwrite_the_first() {
    let folder = test_folder("bad-twice");
    let path = folder.join("settings.json");
    fs::write(&path, "{ first").unwrap();
    let _ = Settings::load(&path);
    fs::write(&path, "{ second").unwrap();
    let (settings, loaded) = Settings::load(&path);
    let second = folder.join("settings.json.bad-2");
    assert_eq!(settings, Settings::default());
    assert_eq!(loaded, Loaded::SetAside(second.clone()));
    assert_eq!(fs::read_to_string(folder.join("settings.json.bad")).unwrap(), "{ first");
    assert_eq!(fs::read_to_string(second).unwrap(), "{ second");
    fs::remove_dir_all(folder).expect("the test's folder removed");
}

/// A name so long that a first copy fits beside it, and no second one: ".bad" is then the longest
/// suffix a file system takes. The disk has room, and the file itself can be written.
fn no_second_copy(folder: &Path) -> PathBuf {
    folder.join(format!("{}.json", "s".repeat(246)))
}

#[test]
fn a_file_that_cannot_be_copied_is_said_not_kept() {
    let folder = test_folder("not-kept");
    let path = no_second_copy(&folder);
    for (text, suffix, aside) in
        [("{ not json", "bad", Aside::Unreadable), (r#"{"tabs":[{"port":"COM4","link":{"baud_rate":4800}}],"presets":[]}"#, "old", Aside::Earlier)]
    {
        fs::write(&path, text).unwrap();
        fs::write(beside(&path, suffix), "an earlier copy").unwrap();
        let (settings, loaded) = Settings::load(&path);
        assert!(matches!(&loaded, Loaded::NotKept(why, _) if *why == aside), "{loaded:?}");
        assert_eq!(settings.general.baud_rate, if aside == Aside::Earlier { 4800 } else { Profile::default().baud_rate });
        assert_eq!(fs::read_to_string(&path).unwrap(), text);
        assert_eq!(fs::read_to_string(beside(&path, suffix)).unwrap(), "an earlier copy", "the copy of before is not written over");
    }
    fs::remove_dir_all(folder).expect("the test's folder removed");
}

#[test]
fn a_file_that_does_not_open_is_not_taken_for_no_file() {
    let folder = test_folder("not-opened");
    // A folder stands for it: no system reads one as a file.
    let (settings, loaded) = Settings::load(&folder);
    assert_eq!(settings, Settings::default());
    assert!(matches!(loaded, Loaded::NotKept(Aside::Unreadable, _)), "{loaded:?}");
    fs::remove_dir_all(folder).expect("the test's folder removed");
}

/// A file nested beyond reason ends as settings, never as a stack overflow: brackets alone, then a
/// key that serde_json reads as JSON within JSON when its `raw_value` feature is on, which went past
/// its limit of depth before 1.0.157 (RUSTSEC-2026-0650).
#[test]
fn a_file_nested_too_deep_does_not_stop_rsc() {
    let folder = test_folder("nested");
    let path = folder.join("settings.json");
    fs::write(&path, "[".repeat(100_000)).unwrap();
    assert_eq!(Settings::load(&path), (Settings::default(), Loaded::SetAside(folder.join("settings.json.bad"))));
    let mut nested = "1".to_owned();
    for _ in 0..400 {
        let text = format!("{}{nested}{}", "[".repeat(120), "]".repeat(120)).replace('\\', "\\u005c").replace('"', "\\u0022");
        nested = format!(r#"{{"$serde_json::private::RawValue":"{text}"}}"#);
    }
    fs::write(&path, nested).unwrap();
    assert_eq!(Settings::load(&path).0, Settings::default());
    fs::remove_dir_all(folder).expect("the test's folder removed");
}

/// A file changed by hand: the tab in front is brought back to one the file holds.
#[test]
fn a_tab_in_front_that_the_file_does_not_hold_is_the_last_one() {
    let folder = test_folder("active");
    let path = folder.join("settings.json");
    fs::write(&path, r#"{"general": {}, "tabs": [{"port": "COM7"}, {"port": "COM8"}], "active": 9}"#).unwrap();
    let (settings, loaded) = Settings::load(&path);
    assert_eq!((loaded, settings.tabs.len(), settings.active), (Loaded::Read, 2, 1));
    fs::remove_dir_all(folder).expect("the test's folder removed");
}
