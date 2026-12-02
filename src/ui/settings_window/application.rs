//! The application's sections of the settings: "Look" and "About", with the licences.

use eframe::egui::{self, Align, RichText};

use std::sync::mpsc::{self, Receiver, TryRecvError};

use super::{CONTROL_HEIGHT, Check, NAME_WIDTH, PROFILE_WIDTH, Palette, Tone, Window, theme, widgets};
use super::rows::plain_row;
use crate::licences;
use crate::settings::{Language, Settings, Theme};
use crate::update::{self, Failure, Outcome};

/// zetaSoft's site, where its logo and its name lead.
const ZETASOFT: &str = "https://zetasoft.fr/";

/// zetaSoft's logo, 96 pixels for 48 points: sharp on a screen of 2 pixels a point.
const ZETASOFT_LOGO: &[u8] = include_bytes!("../../../assets/zetasoft-96.png");

/// The logo's side, in points: a target well above 24 points (WCAG 2.5.8).
const LOGO_SIDE: f32 = 48.0;

/// zetaSoft's logo as a texture: decoded the first time "About" shows, then kept in egui's memory.
fn zetasoft_logo(ctx: &egui::Context) -> egui::TextureHandle {
    let id = egui::Id::new("zetasoft-logo");
    if let Some(texture) = ctx.data(|data| data.get_temp::<egui::TextureHandle>(id)) {
        return texture;
    }
    let icon = eframe::icon_data::from_png_bytes(ZETASOFT_LOGO).unwrap_or_default();
    let image = egui::ColorImage::from_rgba_unmultiplied([icon.width as usize, icon.height as usize], &icon.rgba);
    let texture = ctx.load_texture("zetasoft-logo", image, egui::TextureOptions::LINEAR);
    ctx.data_mut(|data| data.insert_temp(id, texture.clone()));
    texture
}

/// "Check for updates": asked of a thread, or what it found.
pub(super) enum Checking {
    Asked(Receiver<Outcome>),
    Found(Outcome),
}

/// RSC, its version, who makes it, whether a newer version is out (asked of `check` at a click),
/// and the licences of what it is made of: each component, the texts of its licence at a click,
/// and the whole record written to a file. The record is read the first time this section shows.
pub(super) fn about(ui: &mut egui::Ui, window: &mut Window, check: &Check) {
    let dark = ui.visuals().dark_mode;
    let palette = Palette::of(dark);
    let notices = licences::bundled();
    let count = notices.components.len();
    ui.horizontal(|ui| {
        // zetaSoft's logo, a link to its site as the name beside it: named for screen readers, taken
        // by the keyboard, its focus ringed as every control's.
        let texture = zetasoft_logo(ui.ctx());
        let logo = ui.add(egui::Image::from_texture(&texture).fit_to_exact_size(egui::Vec2::splat(LOGO_SIDE)).sense(egui::Sense::click()));
        logo.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Link, true, "zetaSoft, zetasoft.fr"));
        if logo.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(ZETASOFT).clicked() {
            ui.ctx().open_url(egui::OpenUrl::same_tab(ZETASOFT));
        }
        ui.vertical(|ui| {
            ui.label(RichText::new("RSC · Rust Serial Console").strong());
            ui.label(RichText::new(tr!("Version {}", "Version {}", env!("CARGO_PKG_VERSION"))).color(palette.muted));
            widgets::link(ui, "zetaSoft · zetasoft.fr", ZETASOFT);
        });
    });
    ui.add_space(4.0);
    updates(ui, window, check);
    ui.add_space(4.0);
    // RSC's own licence, its text carried as the components' are.
    ui.label(format!("© {} {} · Eclipse Public License 2.0 (EPL-2.0)", licences::YEAR, licences::HOLDER));
    // Where its source is, said as each component's is.
    ui.label(RichText::new(tr!("Source : {}", "Source: {}", licences::SOURCE)).color(palette.muted));
    egui::CollapsingHeader::new(t!("Lire la licence de RSC", "Read RSC's licence")).id_salt("about-own-licence").show(ui, |ui| {
        egui::ScrollArea::both().id_salt("about-own-text").max_height(320.0).auto_shrink([false, true]).show(ui, |ui| {
            ui.add(egui::Label::new(RichText::new(licences::own_licence()).monospace().size(12.0)).extend());
        });
    });
    ui.add_space(8.0);
    ui.label(tr!(
        "RSC est fait de {count} composants libres. Leurs licences demandent que leurs mentions accompagnent chaque copie : les voici, avec leurs textes.",
        "RSC is made of {count} open components. Their licences ask that their notices go with every copy: here they are, with their texts."
    ));
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        let save = theme::secondary_button(ui, t!("Enregistrer les mentions…", "Save the notices…"), true)
            .on_hover_text(t!(
                "La licence de RSC et toutes les mentions de ses composants, dans un fichier texte à joindre à une copie de RSC",
                "RSC's licence and every notice of its components, in a text file to go with a copy of RSC"
            ));
        if save.clicked() {
            window.about_saved = save_notices().or(window.about_saved.take());
        }
        if let Some((said, failed)) = &window.about_saved {
            ui.label(RichText::new(said).color(if *failed { palette.tone(Tone::Bad, dark) } else { palette.muted }));
        }
    });
    ui.add_space(12.0);
    // A label that stays when a name is typed (WCAG 3.3.2), the first word of the field's name
    // (2.5.3).
    ui.horizontal(|ui| {
        ui.label(t!("Chercher", "Find"));
        let search = ui.add(
            egui::TextEdit::singleline(&mut window.about_search)
                .hint_text(t!("Un composant ou une licence", "A component or a licence"))
                .desired_width(PROFILE_WIDTH + NAME_WIDTH)
                .min_size(egui::vec2(0.0, CONTROL_HEIGHT))
                .vertical_align(Align::Center),
        );
        widgets::name(&search, t!("Chercher un composant ou une licence", "Find a component or a licence"));
    });
    let wanted = window.about_search.trim().to_lowercase();
    let shown: Vec<&licences::Component> =
        notices.components.iter().filter(|component| wanted.is_empty() || component.name.to_lowercase().contains(&wanted) || component.licence.to_lowercase().contains(&wanted)).collect();
    ui.label(RichText::new(tr!("{} sur {count}", "{} of {count}", shown.len())).small().color(palette.muted));
    egui::ScrollArea::vertical().id_salt("about-components").max_height(220.0).auto_shrink([false, true]).show(ui, |ui| {
        for component in shown {
            let label = component.label();
            let chosen = window.about_chosen.as_deref() == Some(label.as_str());
            if ui.selectable_label(chosen, format!("{label} · {}", component.licence)).clicked() {
                window.about_reveal = !chosen;
                window.about_chosen = (!chosen).then_some(label);
            }
        }
    });
    let Some(component) = window.about_chosen.as_deref().and_then(|label| notices.components.iter().find(|component| component.label() == label)) else {
        return;
    };
    ui.add_space(12.0);
    let title = ui.label(RichText::new(format!("{} · {}", component.label(), component.licence)).strong());
    if std::mem::take(&mut window.about_reveal) {
        title.scroll_to_me(Some(Align::TOP));
    }
    // Plain text, to read and to copy.
    ui.label(tr!("Source : {}", "Source: {}", component.source));
    if let Some(repository) = &component.repository {
        ui.label(tr!("Dépôt : {repository}", "Repository: {repository}"));
    }
    ui.label(RichText::new(tr!("Dans le programme pour : {}", "In the program for: {}", component.systems.join(", "))).color(palette.muted));
    ui.add_space(6.0);
    // Each line whole, as the licence lays it out: the texts scroll sideways too.
    egui::ScrollArea::both().id_salt("about-texts").max_height(320.0).auto_shrink([false, true]).show(ui, |ui| {
        for text in notices.texts_of(component) {
            ui.label(RichText::new(&text.title).small().color(palette.muted));
            ui.add(egui::Label::new(RichText::new(&text.body).monospace().size(12.0)).extend());
            ui.add_space(8.0);
        }
    });
}

/// "Check for updates" and what it found, on one row: the button, then the state. Nothing goes out
/// without the click; while GitHub is asked, a click more asks nothing. The state is one status for
/// screen readers, announced politely when its words change (WCAG 4.1.3); a newer version comes
/// with a link to its page.
fn updates(ui: &mut egui::Ui, window: &mut Window, check: &Check) {
    let dark = ui.visuals().dark_mode;
    let palette = Palette::of(dark);
    if let Some(Checking::Asked(answer)) = &window.about_update {
        match answer.try_recv() {
            Ok(found) => window.about_update = Some(Checking::Found(found)),
            Err(TryRecvError::Disconnected) => window.about_update = Some(Checking::Found(Outcome::Failed(Failure::Unreachable("the check stopped".into())))),
            Err(TryRecvError::Empty) => (),
        }
    }
    ui.horizontal(|ui| {
        let button = theme::secondary_button(ui, t!("Vérifier les mises à jour", "Check for updates"), true).on_hover_text(t!(
            "Demande à GitHub la dernière version publiée de RSC : rien ne part sans ce clic.",
            "Asks GitHub for the latest version of RSC published: nothing goes out without this click."
        ));
        if button.clicked() && !matches!(window.about_update, Some(Checking::Asked(_))) {
            window.about_update = Some(ask(ui.ctx(), check));
        }
        let Some(state) = &window.about_update else {
            return;
        };
        let (said, color) = match state {
            Checking::Asked(_) => (t!("Vérification…", "Checking…").to_owned(), palette.muted),
            Checking::Found(Outcome::UpToDate { latest }) => {
                (tr!("RSC est à jour : la dernière version publiée est {latest}.", "RSC is up to date: the latest version published is {latest}."), palette.tone(Tone::Good, dark))
            }
            Checking::Found(Outcome::Newer { latest }) => (tr!("RSC {latest} est disponible.", "RSC {latest} is available."), palette.text),
            Checking::Found(Outcome::Failed(failure)) => (tr!("Vérification impossible : {}.", "Could not check: {}.", reason(failure)), palette.tone(Tone::Bad, dark)),
        };
        let id = egui::Id::new("update-state");
        let shown = ui.scope_builder(egui::UiBuilder::new().id(id), |ui| {
            ui.ctx().accesskit_node_builder(ui.unique_id(), |node| {
                node.set_role(egui::accesskit::Role::Status);
                node.set_live(egui::accesskit::Live::Polite);
                node.set_label(said.as_str());
            });
            ui.add(egui::Label::new(RichText::new(&said).color(color)).wrap());
        });
        ui.ctx().accesskit_node_builder(id, |node| node.set_bounds(widgets::bounds(shown.response.rect)));
        if matches!(state, Checking::Found(Outcome::Newer { .. })) {
            widgets::link(ui, t!("Page de la version", "The release's page"), update::PAGE);
        }
    });
}

/// A check for updates asked of a thread of its own, the window woken when it is answered.
fn ask(ctx: &egui::Context, check: &Check) -> Checking {
    let (give, answer) = mpsc::channel();
    let (check, ctx) = (std::sync::Arc::clone(check), ctx.clone());
    let started = std::thread::Builder::new().name("update-check".into()).spawn(move || {
        // The window may be closed by then: nobody to tell.
        let _ = give.send(check());
        ctx.request_repaint();
    });
    match started {
        Ok(_) => Checking::Asked(answer),
        Err(error) => Checking::Found(Outcome::Failed(Failure::Unreachable(error.to_string()))),
    }
}

/// Why a check found nothing, said.
fn reason(failure: &Failure) -> String {
    match failure {
        Failure::Timeout => tr!("pas de réponse de GitHub en {} s", "no answer from GitHub within {} s", update::DEADLINE.as_secs()),
        Failure::Unreachable(detail) => tr!("GitHub injoignable ({detail})", "GitHub could not be reached ({detail})"),
        Failure::Limited => t!("GitHub limite les vérifications sans compte à 60 par heure, réessayez plus tard", "GitHub allows 60 checks an hour without an account, try again later").to_owned(),
        Failure::Status(status, message) if message.is_empty() => tr!("GitHub répond {status}", "GitHub answers {status}"),
        Failure::Status(status, message) => tr!("GitHub répond {status} ({message})", "GitHub answers {status} ({message})"),
        Failure::Unreadable => t!("réponse de GitHub illisible", "GitHub's answer could not be read").to_owned(),
    }
}

/// RSC's licence and the whole record of its components' written where one asks: where it went, or
/// why it did not (then true).
fn save_notices() -> Option<(String, bool)> {
    let path = super::files::save_dialog(t!("Enregistrer les mentions de licences", "Save the licence notices"), "RSC-LICENSES.txt", super::files::Saved::Notices)?;
    Some(match std::fs::write(&path, licences::everything()) {
        Ok(()) => (tr!("Écrites dans {}", "Written to {}", path.display()), false),
        Err(error) => (tr!("Pas écrites : {error}", "Not written: {error}"), true),
    })
}

pub(super) fn look(ui: &mut egui::Ui, settings: &mut Settings) {
    plain_row(ui, t!("Thème", "Theme"), t!("Celui du système suit ses changements ; la console reste sombre.", "The system's follows its changes; the console stays dark."), |ui| {
        widgets::segmented(
            ui,
            &mut settings.theme,
            &[(Theme::System, t!("Système", "System")), (Theme::Light, t!("Clair", "Light")), (Theme::Dark, t!("Sombre", "Dark"))],
            t!("Le thème de la fenêtre", "The window's theme"),
        );
    });
    plain_row(ui, t!("Langue", "Language"), t!("La langue de la fenêtre.", "The window's language."), |ui| {
        widgets::segmented(ui, &mut settings.language, &[(Language::French, "Français"), (Language::English, "English")], t!("Français ou anglais", "French or English"));
    });
}
