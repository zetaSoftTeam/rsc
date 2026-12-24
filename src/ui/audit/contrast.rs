//! Contrast (WCAG 1.4.3, 1.4.11): the formula, every pair of colours the window draws, the
//! measure `contrast`, and the tests that keep the pairs at AA.

use super::*;

/// What a pair of colours must reach.
#[derive(Clone, Copy)]
enum Need {
    /// Text: 4.5:1 (1.4.3, AA). RSC writes at 12 to 16 px, under the 24 px (or 18.7 px bold) of
    /// large text.
    Text,
    /// A component's edge or state, a focus mark, a graphic that carries information: 3:1
    /// (1.4.11, AA).
    Graphic,
    /// No threshold: read beside the others (a button's fill, when its text names it).
    Info,
}

impl Need {
    fn least(self) -> Option<f64> {
        match self {
            Need::Text => Some(4.5),
            Need::Graphic => Some(3.0),
            Need::Info => None,
        }
    }

    fn name(self) -> &'static str {
        match self {
            Need::Text => "text (1.4.3)",
            Need::Graphic => "component or graphic (1.4.11)",
            Need::Info => "information",
        }
    }
}

/// Two colours drawn one on the other, and where.
struct Pair {
    theme: &'static str,
    place: String,
    front: Color32,
    back: Color32,
    need: Need,
}

/// A colour with transparency, as egui keeps it (premultiplied), laid on an opaque one.
fn over(top: Color32, below: Color32) -> Color32 {
    let rest = 1.0 - f32::from(top.a()) / 255.0;
    let channel = |t: u8, b: u8| (f32::from(t) + f32::from(b) * rest).round().min(255.0) as u8;
    Color32::from_rgb(channel(top.r(), below.r()), channel(top.g(), below.g()), channel(top.b(), below.b()))
}

fn hex(color: Color32) -> String {
    format!("#{:02X}{:02X}{:02X}", color.r(), color.g(), color.b())
}

/// Every pair of colours the window draws, read in theme.rs, widgets.rs and the views, and in
/// egui's own drawing where RSC leaves it to egui.
fn pairs() -> Vec<Pair> {
    use Need::{Graphic, Info, Text};
    const TONES: [(Tone, &str); 4] = [(Tone::Neutral, "neutral"), (Tone::Busy, "busy"), (Tone::Good, "good"), (Tone::Bad, "error")];
    const ANSI: [&str; 8] = ["black", "red", "green", "yellow", "blue", "magenta", "cyan", "white"];
    let mut pairs = Vec::new();
    // egui's colours as the theme sets them, where RSC leaves the drawing to egui.
    let ctx = egui::Context::default();
    theme::install(&ctx);
    for dark in [false, true] {
        let theme = if dark { "dark" } else { "light" };
        let p = Palette::of(dark);
        let visuals = ctx.style_of(if dark { egui::Theme::Dark } else { egui::Theme::Light }).visuals.clone();
        let mut add = |place: &str, front: Color32, back: Color32, need: Need| pairs.push(Pair { theme, place: place.to_owned(), front, back, need });
        let selection = |back: Color32| over(visuals.selection.bg_fill, back);
        let control = visuals.widgets.inactive.bg_stroke.color;
        let [primary, primary_hover, primary_press] = theme::button_fills(p.primary);
        let [secondary, secondary_hover, secondary_press] = theme::button_fills(p.secondary);
        // Texts.
        add("text on the page (settings: list of the sections)", p.text, p.page, Text);
        add("text on the card", p.text, p.card, Text);
        add("text in a field", p.text, p.field, Text);
        add("greyed text on the page (settings: help of the section)", p.muted, p.page, Text);
        add("greyed text on the card (notes, state of the log, menus)", p.muted, p.card, Text);
        add("placeholder of an empty field (egui's weak_text_color)", over(visuals.weak_text_color(), p.field), p.field, Text);
        for (tone, name) in TONES.into_iter().skip(1) {
            add(&format!("status line \"{name}\" on the card"), p.tone(tone, dark), p.card, Text);
        }
        add("primary button: text at rest", p.on_primary, primary, Text);
        add("primary button: text hovered", p.on_primary, primary_hover, Text);
        add("primary button: text pressed or focused", p.on_primary, primary_press, Text);
        add("secondary button: text at rest", p.on_secondary, secondary, Text);
        add("secondary button: text hovered", p.on_secondary, secondary_hover, Text);
        add("secondary button: text pressed or focused", p.on_secondary, secondary_press, Text);
        add("chosen tab: text on its fill", p.text, selection(p.card), Text);
        add("selected text in a field", p.text, selection(p.field), Text);
        add("segmented choice: text of the chosen option", p.on_primary, p.primary, Text);
        add("segmented choice: text of the other options", p.text, p.field, Text);
        add("link on the card (\"About\": zetasoft.fr)", visuals.hyperlink_color, p.card, Text);
        add("sign of a newer version: version and arrow on the accent", p.on_primary, p.accent, Text);
        // Components and graphics.
        add("edge of a control (list, field, box) against the card", control, p.card, Graphic);
        add("edge of a control against its fill", control, p.field, Graphic);
        add("sign of a newer version against the card", p.accent, p.card, Graphic);
        // Information : the edge tells the field, not its fill.
        add("fill of a field against the card · information: its edge sets it apart", p.field, p.card, Info);
        add("hover outline (accent) against the card", p.accent, p.card, Graphic);
        add("hover outline (accent) against a field", p.accent, p.field, Graphic);
        add("RSC's focus outline (accent, 2 px) against the card", p.accent, p.card, Graphic);
        add("RSC's focus outline against the page (settings: sections)", p.accent, p.page, Graphic);
        add("RSC's focus outline against a field", p.accent, p.field, Graphic);
        add("RSC's focus outline against the console, the terminal, the plot", p.accent, theme::CONSOLE, Graphic);
        // Information: RSC's own focus ring is drawn outside, against the card.
        add("primary button pressed: egui's outline against its fill · information: RSC's focus outline is outside", p.accent, primary_press, Info);
        add("secondary button pressed: egui's outline against its fill · information: RSC's focus outline is outside", p.accent, secondary_press, Info);
        add("icon button without a frame (×, +): greyed icon on the card", p.muted, p.card, Graphic);
        add("greyed information icon on the card", p.muted, p.card, Graphic);
        add("icon button: icon on its fill", p.on_secondary, secondary, Graphic);
        add("profile pill: icon (accent) on its fill", p.accent, p.field, Graphic);
        add("switch off: track against the card", p.switch_off, p.card, Graphic);
        add("switch on: track against the card", p.accent, p.card, Graphic);
        add("switch off: white knob against the track", Color32::WHITE, p.switch_off, Graphic);
        // Information : the state is told by the track against the card.
        add("switch on: white knob against the track · information: the state reads from the track, against the card", Color32::WHITE, p.accent, Info);
        // Information : the line of the accent under it tells the tab chosen.
        add("chosen tab: its fill against the card · information: the accent line marks it", selection(p.card), p.card, Info);
        add("chosen tab: accent line against the card", p.accent, p.card, Graphic);
        add("chosen section of the settings: accent bar against the page", p.accent, p.page, Graphic);
        add("segmented choice: fill of the chosen option against the frame", p.primary, p.field, Graphic);
        add("segmented choice: edge of the frame against the card", control, p.card, Graphic);
        for (tone, name) in TONES {
            add(&format!("state dot \"{name}\" (tab, status line) on the card"), p.tone(tone, dark), p.card, Graphic);
        }
        add("separation of the console and the plot: handle at rest", p.muted, p.card, Graphic);
        add("separation of the console and the plot: handle hovered", p.text, p.card, Graphic);
        add("mark of the running log on its button", p.tone(Tone::Bad, dark), secondary, Graphic);
        add("bar of the profile edited (settings) against the card", p.accent, p.card, Graphic);
        for index in 0..6 {
            add(
                &format!("menu \"Upper or lower\": square of curve {} on its swatch of the console's background", index + 1),
                theme::curve(index),
                theme::CONSOLE,
                Graphic,
            );
        }
        add("primary button: fill against the card (its text names it)", p.primary, p.card, Info);
        add("secondary button: fill against the card (its text or its icon names it)", p.secondary, p.card, Info);
        add("card against the page", p.card, p.page, Info);
    }
    // The console, the terminal and the curves are dark in both themes.
    let mut add = |place: &str, front: Color32, back: Color32, need: Need| pairs.push(Pair { theme: "both", place: place.to_owned(), front, back, need });
    add("console: text received", theme::CONSOLE_TEXT, theme::CONSOLE, Text);
    add("console: time of a line, prompt of an empty screen", theme::CONSOLE_TIME, theme::CONSOLE, Text);
    add("console: line sent", theme::CONSOLE_SENT, theme::CONSOLE, Text);
    add("console: message from RSC", theme::CONSOLE_NOTICE, theme::CONSOLE, Text);
    add("console: text on the selection", theme::CONSOLE_TEXT, theme::CONSOLE_SELECTION, Text);
    // Information : the text selected stays readable, the line above.
    add("console: fill of the selection against the console · information: the selected text stays readable", theme::CONSOLE_SELECTION, theme::CONSOLE, Info);
    add("terminal: cursor against the background", theme::CONSOLE_TEXT, theme::CONSOLE, Graphic);
    for index in 0..16_u8 {
        let name = format!("console: ANSI colour {index} ({}{})", ANSI[usize::from(index % 8)], if index >= 8 { " bright" } else { "" });
        // Black: the device's program chooses the background it is written on.
        if index == 0 {
            add(
                &format!("{name} · information: the device's program also chooses the background"),
                theme::ink(Kind::Received, Color::Ansi(index), true),
                theme::CONSOLE,
                Info,
            );
        } else {
            add(&name, theme::ink(Kind::Received, Color::Ansi(index), true), theme::CONSOLE, Text);
        }
    }
    // The charts take egui's dark field colour as their background (egui_plot, extreme_bg_color).
    let dark = Palette::of(true);
    add("plot: title", theme::CONSOLE_TEXT, theme::CONSOLE, Text);
    add("plot: \"paused\", prompt without a reading", theme::CONSOLE_TIME, theme::CONSOLE, Text);
    add("plot: marks at full strength (egui_plot fades them when they crowd)", dark.text, dark.field, Text);
    add("plot: text of the legend", dark.text, over(dark.field.gamma_multiply(0.75), dark.field), Text);
    for index in 0..6 {
        add(&format!("curve {} on the chart's background", index + 1), theme::curve(index), dark.field, Graphic);
    }
    pairs
}

/// Every pair drawn, its ratio against its threshold: `contraste.csv`.
#[test]
#[ignore = "a measure of accessibility, run by hand"]
fn contrast() {
    let mut csv = String::from("theme;place;foreground;background;ratio;need;threshold;verdict\n");
    let (mut count, mut failing) = (0, 0);
    for pair in pairs() {
        let measured = ratio(pair.front, pair.back);
        let verdict = match pair.need.least() {
            Some(least) if measured >= least => "pass",
            Some(_) => "fail",
            None => "information",
        };
        count += 1;
        if verdict == "fail" {
            failing += 1;
            println!("{} · {} · {:.2}:1, needs {}", pair.theme, pair.place, measured, pair.need.name());
        }
        let least = pair.need.least().map_or_else(|| "·".to_owned(), |least| format!("{least}"));
        writeln!(csv, "{};{};{};{};{measured:.2};{};{least};{verdict}", pair.theme, cell(&pair.place), hex(pair.front), hex(pair.back), cell(pair.need.name()))
            .unwrap();
    }
    println!("{count} pairs, {failing} failing");
    fs::write(folder().join("contrast.csv"), csv).unwrap();
}

/// The formula of the measure, on ratios known from WCAG's own examples.
#[test]
fn the_contrast_formula_gives_the_known_ratios() {
    assert!((ratio(Color32::BLACK, Color32::WHITE) - 21.0).abs() < 1e-9, "black on white: 21:1");
    assert!((ratio(Color32::WHITE, Color32::WHITE) - 1.0).abs() < 1e-9, "the same colour: 1:1");
    // #767676 is the lightest grey that passes 4.5:1 on white (4.54:1); #777777 fails (4.48:1).
    assert!((ratio(Color32::from_gray(0x76), Color32::WHITE) - 4.54).abs() < 0.005);
    assert!(ratio(Color32::from_gray(0x77), Color32::WHITE) < 4.5);
    assert_eq!(over(Color32::from_rgba_premultiplied(0, 0, 0, 0), Color32::WHITE), Color32::WHITE, "transparent: the colour below");
    // A grey of 64 at half opacity (128 of 255), premultiplied: 64 + 255 × 127/255 = 191.
    assert_eq!(over(Color32::from_rgba_premultiplied(64, 64, 64, 128), Color32::WHITE), Color32::from_gray(191), "half grey on white");
}

/// Each pair of colours drawn reaches its threshold (WCAG 2.2 AA, 1.4.3 and 1.4.11).
#[test]
fn the_colours_drawn_reach_wcag_aa() {
    let failing: Vec<String> = pairs()
        .into_iter()
        .filter_map(|pair| {
            let least = pair.need.least()?;
            let measured = ratio(pair.front, pair.back);
            (measured < least).then(|| format!("{} · {}: {measured:.2}:1, needs {least}:1", pair.theme, pair.place))
        })
        .collect();
    assert!(failing.is_empty(), "{failing:#?}");
}
