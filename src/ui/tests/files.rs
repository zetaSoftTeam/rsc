//! Files: the kinds a save window offers, the settings file of an earlier version, what is
//! written back, the name of a file, egui's memory left out, « À propos » and the licences.

use super::*;

#[test]
fn each_save_window_offers_the_kind_of_its_file_then_every_file() {
    assert_eq!(save_filters(Saved::Journal), [("Journal (*.log)", "log"), ("Tous les fichiers (*.*)", "*")]);
    assert_eq!(save_filters(Saved::Curves)[0], ("CSV (*.csv)", "csv"));
    assert_eq!(save_filters(Saved::Notices)[0], ("Texte (*.txt)", "txt"));
}

#[test]
fn a_settings_file_of_an_earlier_version_is_taken_in_and_said() {
    let fake = FakePorts::default();
    let path = test_settings("taken-in");
    fs::write(&path, r#"{"tabs":[{"port":"COM4","link":{"baud_rate":4800}}],"presets":[]}"#).unwrap();
    let mut harness = harness_at(&fake, path.clone());
    harness.run();
    let kept = path.with_file_name("settings.json.old");
    let text = console_text(harness.state(), 0);
    assert!(text.contains(&format!("Réglages d'une version précédente repris ; l'ancien fichier est gardé dans {}.", kept.display())), "{text}");
    assert!(kept.exists(), "the old file kept");
    assert_eq!(Settings::load(&path).1, Loaded::Read, "written again in this version's form");
}

/// The settings file is never lost: where no copy of it can be made, it stays as it is, whatever is
/// changed in the window, until a copy is made. The name is so long that ".bad" fits after it, and
/// ".bad-2" does not.
#[test]
fn a_settings_file_without_a_copy_is_never_written_over() {
    let earlier = r#"{"tabs":[{"port":"COM4","link":{"baud_rate":4800}}],"presets":[]}"#;
    let refused = ["Réglages illisibles, copie impossible : ", "Réglages d'une version précédente repris, copie impossible : "];
    for (text, suffix, said) in [("{ not json", "bad", refused[0]), (earlier, "old", refused[1])] {
        let path = test_settings("no-copy").with_file_name(format!("{}.json", "s".repeat(246)));
        let in_the_way = path.with_extension(format!("json.{suffix}"));
        fs::write(&path, text).unwrap();
        fs::write(&in_the_way, "an earlier copy").unwrap();
        let mut harness = harness_at(&FakePorts::default(), path.clone());
        harness.run();
        assert!(console_text(harness.state(), 0).contains(said), "{}", console_text(harness.state(), 0));
        harness.state_mut().settings.general.font_size = 15.0;
        harness.run();
        assert_eq!(fs::read_to_string(&path).unwrap(), text, "written over with no copy");
        assert!(console_text(harness.state(), 0).contains("Réglages non enregistrés dans "), "a change not saved is said");
        // The way is clear: the next change is saved, once the file is copied.
        fs::remove_file(&in_the_way).unwrap();
        harness.state_mut().settings.general.font_size = 16.0;
        harness.run();
        assert_eq!(fs::read_to_string(&in_the_way).unwrap(), text, "kept beside");
        assert!(console_text(harness.state(), 0).contains(&in_the_way.display().to_string()), "and said where");
        assert_eq!(Settings::load(&path).0.general.font_size, 16.0);
    }
}

/// A file RSC has no right to read is not a missing one: its place is not taken.
#[cfg(unix)]
#[test]
fn a_settings_file_that_does_not_open_is_never_written_over() {
    use std::os::unix::fs::PermissionsExt;
    let path = test_settings("not-opened");
    fs::write(&path, "{ not json").unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o000)).unwrap();
    let mut harness = harness_at(&FakePorts::default(), path.clone());
    harness.run();
    harness.state_mut().settings.general.font_size = 15.0;
    harness.run();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();
    assert_eq!(fs::read_to_string(&path).unwrap(), "{ not json");
    assert!(console_text(harness.state(), 0).contains("Réglages illisibles, copie impossible : "), "{}", console_text(harness.state(), 0));
}

#[test]
fn the_about_section_lists_the_components_and_shows_their_licence() {
    let notices = crate::licences::bundled();
    let count = notices.components.len();
    let fake = FakePorts::default();
    let mut harness = harness(&fake, Settings::default(), "about");
    harness.state_mut().window = Some(settings_window::Window::at(Section::About, None));
    harness.run();
    harness.get_by_label(&format!(
        "RSC est fait de {count} composants libres. Leurs licences demandent que leurs mentions accompagnent chaque copie : les voici, avec leurs textes."
    ));
    harness.get_by_label(&format!("{count} sur {count}"));
    let egui = notices.components.iter().find(|component| component.name == "egui").expect("egui");
    harness.get_by_label(&format!("{} · {}", egui.label(), egui.licence));
    // Searched for: serialport alone.
    if let Some(window) = &mut harness.state_mut().window {
        window.about_search = "serialport".into();
    }
    harness.run();
    harness.get_by_label(&format!("1 sur {count}"));
    assert!(harness.query_by_label(&format!("{} · {}", egui.label(), egui.licence)).is_none(), "egui is not shown");
    let serialport = notices.components.iter().find(|component| component.name == "serialport").expect("serialport");
    // The list brought into view first, under its search field: it starts low in the section,
    // and egui scrolls only the innermost area to a row of it.
    let row = format!("{} · {}", serialport.label(), serialport.licence);
    harness.get_by_label("Chercher un composant ou une licence").scroll_to_me();
    harness.run();
    harness.get_by_label(&row).click();
    harness.run();
    // Its source, and its licence's texts.
    harness.get_by_label(&format!("Source : {}", serialport.source));
    harness.get_by_label_contains("Mozilla Public License Version 2.0");
}

#[test]
fn the_components_are_searched_by_their_licence_too() {
    let notices = crate::licences::bundled();
    let serialport = notices.components.iter().find(|component| component.name == "serialport").expect("serialport");
    assert!(serialport.licence.contains("MPL-2.0") && !serialport.name.contains("mpl"), "found by its licence alone");
    let fake = FakePorts::default();
    let mut harness = harness(&fake, Settings::default(), "about-licence");
    let mut window = settings_window::Window::at(Section::About, None);
    window.about_search = "mpl-2.0".into();
    harness.state_mut().window = Some(window);
    harness.run();
    harness.get_by_label(&format!("{} · {}", serialport.label(), serialport.licence));
}

#[test]
fn the_about_section_gives_rsc_s_own_licence() {
    let fake = FakePorts::default();
    let mut harness = harness(&fake, Settings::default(), "about-own");
    harness.state_mut().window = Some(settings_window::Window::at(Section::About, None));
    harness.run();
    harness.get_by_label(&format!("© {} {} · Eclipse Public License 2.0 (EPL-2.0)", crate::licences::YEAR, crate::licences::HOLDER));
    harness.get_by_label("Source : https://github.com/zetaSoftTeam/rsc");
    assert!(harness.query_by_label_contains("Exhibit A").is_none(), "folded at first");
    harness.get_by_label("Lire la licence de RSC").click();
    harness.run();
    harness.get_by_label_contains("Exhibit A - Form of Secondary Licenses Notice");
}

/// The addresses the last frame asked the system to open.
pub(super) fn opened(harness: &Harness<'static, App>) -> Vec<String> {
    let commands = &harness.output().platform_output.commands;
    commands.iter().filter_map(|command| if let egui::OutputCommand::OpenUrl(open) = command { Some(open.url.clone()) } else { None }).collect()
}

/// zetaSoft's logo of `side` points: the window's, 24 at the right of its tabs, or that of "About",
/// 48. The two are the same link, with the same name (WCAG 3.2.4).
fn zetasoft_logo<'a>(harness: &'a Harness<'static, App>, side: f32) -> egui_kittest::Node<'a> {
    harness
        .query_all_by_label("zetaSoft, zetasoft.fr")
        .find(|node| (node.rect().width() - side).abs() < 0.5)
        .unwrap_or_else(|| panic!("zetaSoft's logo of {side} points"))
}

#[test]
fn the_window_s_logo_opens_zetasoft_fr() {
    use egui_kittest::kittest::NodeT;
    let fake = FakePorts::default();
    let mut harness = harness(&fake, Settings::default(), "window-zetasoft");
    harness.run();
    assert!(opened(&harness).is_empty(), "nothing opened by itself");
    assert_eq!(zetasoft_logo(&harness, 24.0).accesskit_node().role(), egui::accesskit::Role::Link);
    zetasoft_logo(&harness, 24.0).click();
    harness.step();
    assert_eq!(opened(&harness), ["https://zetasoft.fr/"]);
}

#[test]
fn the_about_section_s_logo_and_link_open_zetasoft_fr() {
    let fake = FakePorts::default();
    let mut harness = harness(&fake, Settings::default(), "about-zetasoft");
    harness.state_mut().window = Some(settings_window::Window::at(Section::About, None));
    harness.run();
    assert!(opened(&harness).is_empty(), "nothing opened by itself");
    // The logo decoded at its 96 pixels: not the empty image a broken file would leave.
    let logo = harness.ctx.data(|data| data.get_temp::<egui::TextureHandle>(egui::Id::new("zetasoft-logo"))).expect("the logo's texture");
    assert_eq!(logo.size(), [96, 96]);
    // Both are links for screen readers: egui's selectable text would make the second a label.
    {
        use egui_kittest::kittest::NodeT;
        assert_eq!(zetasoft_logo(&harness, 48.0).accesskit_node().role(), egui::accesskit::Role::Link, "the logo");
        assert_eq!(harness.get_by_label("zetaSoft · zetasoft.fr").accesskit_node().role(), egui::accesskit::Role::Link, "the link");
    }
    // The logo and the link, with the mouse.
    zetasoft_logo(&harness, 48.0).click();
    harness.step();
    assert_eq!(opened(&harness), ["https://zetasoft.fr/"], "the logo");
    harness.run();
    harness.get_by_label("zetaSoft · zetasoft.fr").click();
    harness.step();
    assert_eq!(opened(&harness), ["https://zetasoft.fr/"], "the link");
    harness.run();
    // The logo with the keyboard: its focus, then Enter, which acts as it goes down.
    zetasoft_logo(&harness, 48.0).focus();
    harness.run();
    harness.key_down(egui::Key::Enter);
    harness.step();
    assert_eq!(opened(&harness), ["https://zetasoft.fr/"], "Enter on the logo");
    harness.key_up(egui::Key::Enter);
    harness.run();
}

/// Frames until the status of the check for updates says `said`, or the deadline.
pub(super) fn until_the_update_says(harness: &mut Harness<'static, App>, said: &str) {
    use egui_kittest::kittest::NodeT;
    let start = Instant::now();
    while !harness.query_all_by_label(said).any(|node| node.accesskit_node().role() == egui::accesskit::Role::Status) {
        assert!(start.elapsed() < DEADLINE, "« {said} »: not within {DEADLINE:?}");
        harness.step();
        std::thread::sleep(Duration::from_millis(10));
    }
}

#[test]
fn checking_for_updates_asks_at_a_click_and_says_what_it_found() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::{Arc, Mutex, mpsc};

    use crate::update::{Failure, Outcome, PAGE};
    // Each check waits for the answer the test gives it, and is counted.
    let (give, answers) = mpsc::channel::<Outcome>();
    let answers = Mutex::new(answers);
    let asked = Arc::new(AtomicUsize::new(0));
    let counted = Arc::clone(&asked);
    let machine = Machine::of(FakePorts::default()).checking(move || {
        counted.fetch_add(1, Ordering::SeqCst);
        answers.lock().unwrap().recv().unwrap_or(Outcome::Failed(Failure::Unreadable))
    });
    let path = test_settings("updates");
    // The check at start off: this test is that of the button.
    Settings { check_at_start: false, ..Settings::default() }.save(&path).unwrap();
    let mut harness = Harness::builder().with_size(egui::vec2(1100.0, 720.0)).build_eframe(move |cc| App::new(&cc.egui_ctx, Some(path), machine, clock));
    harness.state_mut().window = Some(settings_window::Window::at(Section::About, None));
    harness.run();
    assert_eq!(asked.load(Ordering::SeqCst), 0, "nothing asked without the click");
    assert!(harness.query_by_label_contains("Vérification").is_none(), "no state before the click");
    // Asked: said while GitHub answers; a click more asks nothing.
    harness.get_by_label("Vérifier les mises à jour").click();
    harness.run();
    until_the_update_says(&mut harness, "Vérification…");
    harness.get_by_label("Vérifier les mises à jour").click();
    harness.run();
    give.send(Outcome::UpToDate { latest: "0.1.1".into() }).unwrap();
    until_the_update_says(&mut harness, "RSC est à jour : la dernière version publiée est 0.1.1.");
    assert_eq!(asked.load(Ordering::SeqCst), 1, "one request for the two clicks");
    assert!(harness.query_by_label("Page de la version").is_none(), "no page when up to date");
    // A newer version, and its page at a click.
    harness.get_by_label("Vérifier les mises à jour").click();
    harness.run();
    give.send(Outcome::Newer { latest: "0.2.1".into() }).unwrap();
    until_the_update_says(&mut harness, "RSC 0.2.1 est disponible.");
    harness.get_by_label("Page de la version").click();
    harness.step();
    assert_eq!(opened(&harness), [PAGE]);
    harness.run();
    // What GitHub refuses, and why.
    for (failure, said) in [
        (Failure::Limited, "Vérification impossible : GitHub limite les vérifications sans compte à 60 par heure, réessayez plus tard."),
        (Failure::Status(404, "Not Found".into()), "Vérification impossible : GitHub répond 404 (Not Found)."),
        (Failure::Timeout, "Vérification impossible : pas de réponse de GitHub en 10 s."),
        (Failure::Unreachable("dns failed".into()), "Vérification impossible : GitHub injoignable."),
        (Failure::Unreadable, "Vérification impossible : réponse de GitHub illisible."),
    ] {
        harness.get_by_label("Vérifier les mises à jour").click();
        harness.run();
        give.send(Outcome::Failed(failure)).unwrap();
        until_the_update_says(&mut harness, said);
    }
    assert_eq!(asked.load(Ordering::SeqCst), 7, "one request a click, none while one is out");
}

#[test]
fn a_licence_text_keeps_its_lines_whole() {
    let notices = crate::licences::bundled();
    let serialport = notices.components.iter().find(|component| component.name == "serialport").expect("serialport");
    // Its package's notice: 2 lines, the first of 98 characters, longer than the section is wide.
    let notice = notices.texts_of(serialport).find(|text| text.title == "LICENSE.txt").expect("its notice");
    assert_eq!(notice.body.lines().map(|line| line.chars().count()).collect::<Vec<_>>().len(), 2);
    let fake = FakePorts::default();
    let mut harness = harness(&fake, Settings::default(), "licence-lines");
    let mut window = settings_window::Window::at(Section::About, None);
    // Searched for: in the list's view, where a click reaches it.
    window.about_search = "serialport".into();
    harness.state_mut().window = Some(window);
    harness.run();
    // The list brought into view first, under its search field: it starts low in the section,
    // and egui scrolls only the innermost area to a row of it.
    let row = format!("{} · {}", serialport.label(), serialport.licence);
    harness.get_by_label("Chercher un composant ou une licence").scroll_to_me();
    harness.run();
    harness.get_by_label(&row).click();
    harness.run();
    let shown = harness.get_by_label(&notice.body).rect();
    let row = harness.ctx.fonts_mut(|fonts| fonts.row_height(&egui::FontId::monospace(12.0)));
    assert!(shown.height() < 2.5 * row, "{} px high, rows of {row} px: a line is cut", shown.height());
}

/// Not cut at the edge either: the text is as wide as its longest line, and scrolls sideways.
#[test]
fn a_licence_line_goes_past_the_width_of_the_section() {
    let notices = crate::licences::bundled();
    let serialport = notices.components.iter().find(|component| component.name == "serialport").expect("serialport");
    let notice = notices.texts_of(serialport).find(|text| text.title == "LICENSE.txt").expect("its notice");
    let longest = notice.body.lines().map(|line| line.chars().count()).max().unwrap_or_default();
    let fake = FakePorts::default();
    let mut harness = harness(&fake, Settings::default(), "licence-width");
    let mut window = settings_window::Window::at(Section::About, None);
    window.about_search = "serialport".into();
    harness.state_mut().window = Some(window);
    harness.run();
    harness.get_by_label("Chercher un composant ou une licence").scroll_to_me();
    harness.run();
    harness.get_by_label(&format!("{} · {}", serialport.label(), serialport.licence)).click();
    harness.run();
    let shown = harness.get_by_label(&notice.body).rect().width();
    let letter = harness.ctx.fonts_mut(|fonts| fonts.glyph_width(&egui::FontId::monospace(12.0), 'm'));
    let whole = letter * f32::from(u16::try_from(longest).unwrap());
    assert!(shown > whole - letter, "{shown} px wide, {whole} px for {longest} characters");
}

#[test]
fn a_file_of_an_earlier_version_is_written_again_in_the_new_form() {
    let path = test_settings("converted");
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(
        &path,
        r#"{"tabs":[{"port":"COM23","equipment":"Nano","link":{"baud_rate":115200,"data_bits":8,"parity":"none","stop_bits":"one","flow_control":"none","dtr":true,"rts":true},"line_ending":"lf","preset":"Usine"}],
                "active":0,"presets":[{"name":"Usine","link":{"baud_rate":115200,"data_bits":8,"parity":"none","stop_bits":"one","flow_control":"none","dtr":true,"rts":true},"line_ending":"lf"}],
                "equipments":[{"name":"Nano","usb":{"vid":4292,"pid":60000,"serial":"0A1B"},"last_port":"COM23","preset":"Usine"}],"font_size":9.5,"theme":"system","language":"fr"}"#,
    )
    .unwrap();
    let fake = FakePorts::default();
    let mut harness = harness_at(&fake, path.clone());
    harness.run();
    let text = fs::read_to_string(&path).unwrap();
    assert!(text.contains("\"general\"") && !text.contains("\"presets\""), "{text}");
    let (settings, loaded) = Settings::load(&path);
    assert_eq!((loaded, settings.general.font_size, settings.tabs[0].device.as_deref()), (Loaded::Read, 9.5, Some("Nano")));
    assert!(!path.with_extension("json.bad").exists() && !path.with_file_name("settings.json.bad").exists(), "nothing set aside");
}

#[test]
fn a_general_profile_written_in_full_is_written_again_by_its_differences() {
    let path = test_settings("rewritten");
    let mut full = serde_json::to_value(Profile::default()).unwrap();
    full["font_size"] = serde_json::json!(9.5);
    fs::write(&path, serde_json::json!({ "general": full, "tabs": [{ "port": "COM23" }], "active": 0 }).to_string()).unwrap();
    let fake = FakePorts::default();
    harness_at(&fake, path.clone()).run();
    let text = fs::read_to_string(&path).unwrap();
    let value: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert_eq!(value["general"], serde_json::json!({ "font_size": 9.5 }), "{value}");
    // In its form now: started again, nothing is written.
    harness_at(&fake, path.clone()).run();
    assert_eq!(fs::read_to_string(&path).unwrap(), text);
}

/// eframe's storage, in memory: what app.ron holds.
#[derive(Default)]
struct Stored(std::collections::BTreeMap<String, String>);

impl eframe::Storage for Stored {
    fn get_string(&self, key: &str) -> Option<String> {
        self.0.get(key).cloned()
    }

    fn set_string(&mut self, key: &str, value: String) {
        self.0.insert(key.to_owned(), value);
    }

    fn remove_string(&mut self, key: &str) {
        self.0.remove(key);
    }

    fn flush(&mut self) {}
}

#[test]
fn eframe_keeps_the_window_place_but_not_egui_memory() {
    let fake = FakePorts::with(&["COM7"]);
    let mut harness = harness(&fake, on("COM7"), "egui-memory");
    assert!(!eframe::App::persist_egui_memory(harness.state()), "app.ron would weigh 18 KB of egui's memory");
    // An app.ron of an earlier version: egui's memory goes, the window's place stays.
    let mut stored = Stored::default();
    stored.0.insert("egui".into(), "(options:(theme_preference:System))".into());
    stored.0.insert("window".into(), "(inner_size_points:Some((1100.0,720.0)))".into());
    eframe::App::save(harness.state_mut(), &mut stored);
    assert_eq!(stored.0.keys().map(String::as_str).collect::<Vec<_>>(), ["window"]);
}

#[test]
fn a_file_name_is_made_of_the_tab_name() {
    assert_eq!(file_stem("/dev/ttyUSB0"), "ttyUSB0");
    assert_eq!(file_stem("COM23"), "COM23");
    assert_eq!(file_stem("Carte Nano / rev D"), "Carte-Nano---rev-D");
    assert_eq!(file_stem(r"\\.\COM23"), "COM23");
    assert_eq!(file_stem("///"), "rsc");
}

#[test]
fn a_dragged_value_is_written_once_its_button_is_released() {
    use egui_kittest::kittest::NodeT;
    let fake = FakePorts::default();
    let mut harness = harness(&fake, Settings::default(), "drag-save");
    let path = harness.state().path.clone().expect("a settings file");
    harness.state_mut().window = Some(settings_window::Window::at(Section::Console, None));
    harness.run();
    let size = harness
        .query_all(egui_kittest::kittest::by().role(egui::accesskit::Role::SpinButton))
        .find(|node| node.accesskit_node().numeric_value() == Some(13.0))
        .expect("the text size, 13 points")
        .rect()
        .center();
    harness.hover_at(size);
    harness.drag_at(size);
    harness.step();
    for step in 1..=10 {
        harness.hover_at(size + egui::vec2(5.0 * step as f32, 0.0));
        harness.step();
    }
    // Changed at each frame of the drag, written at none of them.
    let dragged = harness.state().settings.general.font_size;
    assert!(dragged > 13.0, "the drag changes the size: {dragged}");
    assert_eq!(Settings::load(&path).0.general.font_size, 13.0, "nothing written while the button is held");
    harness.drop_at(size + egui::vec2(50.0, 0.0));
    harness.step();
    harness.step();
    let released = harness.state().settings.general.font_size;
    assert_eq!(Settings::load(&path).0.general.font_size, released, "written at the release");
}
