//! The check for updates at start: asked once, the sign of a newer version at the left of
//! zetaSoft's logo, nothing said of a failure, the switch that turns it off, and the detail of a
//! failure on a line of its own.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, mpsc};

use egui_kittest::kittest::NodeT;

use super::files::{opened, until_the_update_says};
use super::*;
use crate::update::{Failure, Outcome, PAGE};

/// The sign's name when 0.2.1 is out.
const SIGN: &str = "RSC 0.2.1 est disponible : ouvrir la page de la version";

/// The window on `settings` and `fake`, at `size`, its checks for updates answered by `answer`:
/// with the number of checks asked.
fn checked(
    fake: &FakePorts,
    settings: Settings,
    test: &str,
    size: egui::Vec2,
    answer: impl Fn() -> Outcome + Send + Sync + 'static,
) -> (Harness<'static, App>, Arc<AtomicUsize>) {
    let asked = Arc::new(AtomicUsize::new(0));
    let counted = Arc::clone(&asked);
    let machine = Machine::of(fake.clone()).checking(move || {
        counted.fetch_add(1, Ordering::SeqCst);
        answer()
    });
    let path = test_settings(test);
    settings.save(&path).unwrap();
    let harness = Harness::builder().with_size(size).build_eframe(move |cc| App::new(&cc.egui_ctx, Some(path), machine, clock));
    (harness, asked)
}

fn start_size() -> egui::Vec2 {
    egui::vec2(1100.0, 720.0)
}

/// Frames until the last check has its answer, then a few more for what it shows.
fn until_answered(harness: &mut Harness<'static, App>) {
    until(harness, "the check's answer", |app| app.updates.found());
    harness.run();
}

/// The window's logo, 24 points.
fn window_logo<'a>(harness: &'a Harness<'static, App>) -> egui_kittest::Node<'a> {
    harness.query_all_by_label("zetaSoft, zetasoft.fr").find(|node| (node.rect().width() - 24.0).abs() < 0.5).expect("the window's logo")
}

#[test]
fn the_check_at_start_asks_once_and_shows_the_sign_of_a_newer_version() {
    let (mut harness, asked) =
        checked(&FakePorts::default(), Settings::default(), "update-at-start", start_size(), || Outcome::Newer { latest: "0.2.1".into() });
    until_answered(&mut harness);
    for _ in 0..20 {
        harness.step();
    }
    assert_eq!(asked.load(Ordering::SeqCst), 1, "one request at start, none more");
    // A link, named with the version it shows and no glyph, a target of 24 × 24 at least, taken by
    // the keyboard; at the left of the logo.
    let sign = harness.get_by_label(SIGN);
    assert_eq!(sign.accesskit_node().role(), egui::accesskit::Role::Link);
    assert!(!SIGN.chars().any(|c| ('\u{e000}'..='\u{f8ff}').contains(&c)), "no glyph in the name");
    assert!(sign.rect().width() >= 24.0 && sign.rect().height() >= 24.0, "a target of 24 × 24 at least: {:?}", sign.rect());
    assert!(sign.accesskit_node().data().supports_action(egui::accesskit::Action::Focus), "taken by the keyboard");
    let logo = window_logo(&harness);
    assert!(sign.rect().right() <= logo.rect().left(), "at the left of the logo: {:?}, {:?}", sign.rect(), logo.rect());
    // The answer of the start is read in "About" too.
    harness.state_mut().window = Some(settings_window::Window::at(Section::About, None));
    harness.run();
    until_the_update_says(&mut harness, "RSC 0.2.1 est disponible.");
}

#[test]
fn no_sign_when_up_to_date_or_when_the_check_fails() {
    for (outcome, about) in [
        (Outcome::UpToDate { latest: "0.2.0".into() }, Some("RSC est à jour : la dernière version publiée est 0.2.0.")),
        (Outcome::Failed(Failure::Unreachable("dns failed".into())), None),
        (Outcome::Failed(Failure::Timeout), None),
    ] {
        let test = format!("update-no-sign-{}", about.is_some());
        let given = outcome.clone();
        let (mut harness, asked) = checked(&FakePorts::default(), Settings::default(), &test, start_size(), move || given.clone());
        until_answered(&mut harness);
        assert_eq!(asked.load(Ordering::SeqCst), 1, "{outcome:?}: asked at start");
        assert!(harness.query_by_label_contains("est disponible").is_none(), "{outcome:?}: no sign");
        harness.state_mut().window = Some(settings_window::Window::at(Section::About, None));
        harness.run();
        match about {
            // Up to date: said in "About".
            Some(said) => until_the_update_says(&mut harness, said),
            // A failure at start: said nowhere.
            None => {
                assert!(harness.query_by_label_contains("Vérification").is_none(), "{outcome:?}: no state in About");
                assert!(harness.query_by_label_contains("Détail technique").is_none(), "{outcome:?}: no detail in About");
            }
        }
    }
}

#[test]
fn the_switch_turns_the_check_at_start_off_and_is_kept() {
    let path = test_settings("update-switch");
    Settings::default().save(&path).unwrap();
    assert!(!fs::read_to_string(&path).unwrap().contains("check_at_start"), "on: not written");
    let (mut harness, asked) = {
        let asked = Arc::new(AtomicUsize::new(0));
        let counted = Arc::clone(&asked);
        let machine = Machine::of(FakePorts::default()).checking(move || {
            counted.fetch_add(1, Ordering::SeqCst);
            Outcome::UpToDate { latest: "0.2.0".into() }
        });
        let at = path.clone();
        (Harness::builder().with_size(start_size()).build_eframe(move |cc| App::new(&cc.egui_ctx, Some(at), machine, clock)), asked)
    };
    until_answered(&mut harness);
    assert_eq!(asked.load(Ordering::SeqCst), 1);
    harness.state_mut().window = Some(settings_window::Window::at(Section::About, None));
    harness.run();
    let switch = harness.get_by_label("Vérifier les mises à jour à l'ouverture");
    assert_eq!(switch.accesskit_node().toggled(), Some(egui::accesskit::Toggled::True), "on by default");
    switch.click();
    harness.run();
    assert_eq!(harness.get_by_label("Vérifier les mises à jour à l'ouverture").accesskit_node().toggled(), Some(egui::accesskit::Toggled::False));
    // Kept in the file, and read again: the next start asks nothing.
    let text = fs::read_to_string(&path).unwrap();
    assert!(text.contains("\"check_at_start\": false"), "{text}");
    assert!(!Settings::load(&path).0.check_at_start);
    drop(harness);
    let (mut again, asked_again) = {
        let asked = Arc::new(AtomicUsize::new(0));
        let counted = Arc::clone(&asked);
        let machine = Machine::of(FakePorts::default()).checking(move || {
            counted.fetch_add(1, Ordering::SeqCst);
            Outcome::Newer { latest: "0.2.1".into() }
        });
        (Harness::builder().with_size(start_size()).build_eframe(move |cc| App::new(&cc.egui_ctx, Some(path), machine, clock)), asked)
    };
    for _ in 0..20 {
        again.step();
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(asked_again.load(Ordering::SeqCst), 0, "off: nothing asked at start");
    assert!(again.query_by_label(SIGN).is_none(), "and no sign");
}

#[test]
fn the_sign_opens_the_release_page() {
    let (mut harness, _) = checked(&FakePorts::default(), Settings::default(), "update-sign-page", start_size(), || Outcome::Newer { latest: "0.2.1".into() });
    until_answered(&mut harness);
    harness.get_by_label(SIGN).click();
    harness.step();
    assert_eq!(opened(&harness), [PAGE], "at a click");
    harness.run();
    // With the keyboard: its focus, then Enter, which acts as it goes down.
    harness.get_by_label(SIGN).focus();
    harness.run();
    harness.key_down(egui::Key::Enter);
    harness.step();
    assert_eq!(opened(&harness), [PAGE], "at Enter");
    harness.key_up(egui::Key::Enter);
    harness.run();
}

#[test]
fn the_sign_keeps_the_left_of_the_logo_down_to_the_least_size() {
    // One tab connected, then three: from the start's width down to the least, by 10 points, the
    // state line goes up beside the tabs, then down again, as the row has room for it, the sign
    // counted.
    for tabs in [1, 3] {
        for width in (MIN_SIZE.x as u32..=1100).step_by(10) {
            let size = egui::vec2(width as f32, MIN_SIZE.y);
            let fake = FakePorts::with(&["COM7"]);
            let mut settings = on("COM7");
            settings.tabs.extend((1..tabs).map(|i| settings::Tab { port: format!("COM{}", 20 + i), ..settings::Tab::default() }));
            let (mut harness, _) = checked(&fake, settings, &format!("update-sign-width-{tabs}-{width}"), size, || Outcome::Newer { latest: "0.2.1".into() });
            until_answered(&mut harness);
            harness.get_by_label("Connecter").click();
            until(&mut harness, "connected", |app| app.sessions[0].is_open());
            harness.run();
            let at = format!("{tabs} tabs, {width} points");
            let sign = harness.get_by_label(SIGN).rect();
            let logo = window_logo(&harness).rect();
            assert!(sign.right() <= logo.left(), "{at}: at the left of the logo: {sign:?}, {logo:?}");
            assert!(logo.right() <= size.x, "{at}: the logo in the window: {logo:?}");
            // Nothing of the row of the tabs under the sign: the tabs, their buttons, the state line.
            let row = sign.y_range();
            let others: Vec<(String, egui::Rect)> = harness
                .query_all(egui_kittest::kittest::by())
                .filter(|node| node.accesskit_node().label().is_some_and(|label| label != SIGN && !label.starts_with("zetaSoft")))
                .map(|node| (node.accesskit_node().label().unwrap_or_default().to_string(), node.rect()))
                .filter(|(_, rect)| rect.y_range().intersects(row) && rect.width() > 0.0 && rect.width() < size.x - 40.0)
                .collect();
            for (label, rect) in &others {
                assert!(!rect.intersects(sign.shrink(0.5)), "{at}: « {label} » {rect:?} under the sign {sign:?}");
            }
            assert!(others.iter().any(|(label, _)| label.starts_with("COM7")), "{at}: the tab is in the row: {others:?}");
        }
    }
}

#[test]
fn a_failure_s_detail_is_on_a_line_of_its_own() {
    let settings = Settings { check_at_start: false, ..Settings::default() };
    let (mut harness, _) =
        checked(&FakePorts::default(), settings, "update-detail", start_size(), || Outcome::Failed(Failure::Unreachable("dns failed".into())));
    harness.state_mut().window = Some(settings_window::Window::at(Section::About, None));
    harness.run();
    harness.get_by_label("Vérifier les mises à jour").click();
    harness.run();
    until_the_update_says(&mut harness, "Vérification impossible : GitHub injoignable.");
    let state = harness
        .query_all_by_label("Vérification impossible : GitHub injoignable.")
        .find(|node| node.accesskit_node().role() == egui::accesskit::Role::Status)
        .expect("the state")
        .rect();
    let detail = harness.get_by_label("Détail technique : dns failed").rect();
    assert!(detail.top() >= state.bottom(), "under the state: {detail:?}, {state:?}");
}

#[test]
fn a_click_during_the_check_at_start_asks_nothing_more_and_says_its_failure() {
    // The check of the start waits for the answer the test gives it.
    let (give, answers) = mpsc::channel::<Outcome>();
    let answers = Mutex::new(answers);
    let (mut harness, asked) = checked(&FakePorts::default(), Settings::default(), "update-click-during", start_size(), move || {
        answers.lock().unwrap().recv().unwrap_or(Outcome::Failed(Failure::Unreadable))
    });
    harness.state_mut().window = Some(settings_window::Window::at(Section::About, None));
    harness.run();
    assert!(harness.query_by_label_contains("Vérification").is_none(), "the check of the start, unsaid");
    harness.get_by_label("Vérifier les mises à jour").click();
    harness.run();
    until_the_update_says(&mut harness, "Vérification…");
    give.send(Outcome::Failed(Failure::Timeout)).unwrap();
    until_the_update_says(&mut harness, "Vérification impossible : pas de réponse de GitHub en 10 s.");
    assert_eq!(asked.load(Ordering::SeqCst), 1, "the click took the check out, with no request more");
}
