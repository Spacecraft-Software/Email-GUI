//! Appearance themes: the Steelbore palettes over libadwaita's own look.
//!
//! [`crate::desktop::steelbore`] holds the palettes and decides which one is on screen; this
//! module keeps the decision, applies it to libadwaita (one CSS provider and the light/dark
//! scheme), and tells whoever bakes colors into something of its own when it changes.
//!
//! A palette is replaced whole and at once: the provider is reloaded in a single step, with the
//! light/dark scheme that belongs to the palette's canvas.
//!
//! Everything downstream follows from libadwaita's named colors: the static stylesheet
//! references them (`@window_bg_color` and friends), and the reader, the composer and the
//! scheme-dependent CSS read the palette too, so a theme reaches message content as well.

use std::cell::RefCell;

use crate::config::AppTheme;
use crate::desktop::steelbore::resolution::{Declared, Request, Resolved, Scheme};
use crate::desktop::steelbore::{self, Family, Tokens};

/// No theme picked here: the declared one, or the default. What an unset setting saves as.
pub(crate) const SYSTEM_ID: &str = "system";

/// A theme in the picker: a palette and its counterpart of the other polarity.
pub(crate) struct Card {
    pub(crate) id: &'static str,
    pub(crate) label: &'static str,
}

/// The themes in picker order, each by the palette it is named after. Its counterpart is the
/// other half of the card, so a light palette is listed only when no dark one leads to it.
pub(crate) const CARDS: [Card; 11] = [
    Card::new("steelbore", "Steelbore Modern"),
    Card::new("steelbore-blue", "Steelbore Blue"),
    Card::new("steelbore-magnetar", "Steelbore Magnetar"),
    Card::new("steelbore-biolume", "Steelbore Biolume"),
    Card::new("steelbore-navywhite", "Steelbore NavyWhite"),
    Card::new("tokyonight", "Tokyo Night"),
    Card::new("steelbore-hanzosteel", "Hanzo Steel"),
    Card::new("steelbore-blackpinkpanther", "BlackPinkPanther"),
    Card::new("steelbore-green", "Steelbore Green"),
    Card::new("steelbore-greenalt", "Steelbore Green Alt"),
    Card::new("steelbore-umbra-cvd", "Steelbore Umbra"),
];

impl Card {
    const fn new(id: &'static str, label: &'static str) -> Self {
        Self { id, label }
    }

    /// Its light palette and its dark one.
    pub(crate) fn pair(&self) -> Option<(&'static Tokens, &'static Tokens)> {
        let one: &Family = steelbore::family(self.id)?;
        let (own, other) = (steelbore::tokens(one.base)?, steelbore::tokens(one.pair)?);
        Some(if one.dark { (other, own) } else { (own, other) })
    }
}

/// What is asked for and what came of it.
struct State {
    declared: Declared,
    /// The theme picked in Settings, as saved.
    picked: String,
    style: AppTheme,
    resolved: Resolved,
    provider: gtk::CssProvider,
}

impl State {
    fn request(&self) -> Request<'_> {
        Request {
            picked: picked(&self.picked),
            style: self.style,
            high_contrast: adw::StyleManager::default().is_high_contrast(),
        }
    }
}

thread_local! {
    static STATE: RefCell<Option<State>> = const { RefCell::new(None) };
    /// Who wants telling when the theme changes. A watcher that returns `false` (its widget is
    /// gone) is dropped.
    static WATCHERS: RefCell<Vec<Box<dyn Fn() -> bool>>> = const { RefCell::new(Vec::new()) };
}

/// The theme a saved setting names; none for "follow the system".
fn picked(id: &str) -> Option<&str> {
    (!id.is_empty() && id != SYSTEM_ID).then_some(id)
}

/// Install the theme provider and paint the theme `id` in the style `style`.
///
/// Call once, early in app startup and *before* anything else listens for the color scheme:
/// the palette has to be in place by the time the scheme-dependent CSS and the reader read the
/// theme's colors back on a light/dark flip, and GTK runs `notify::dark` handlers in the order
/// they were connected.
pub(crate) fn install(id: &str, style: AppTheme) {
    let provider = gtk::CssProvider::new();
    if let Some(display) = gtk::gdk::Display::default() {
        // Above the static stylesheet and the scheme-dependent provider, so a theme's colors
        // win wherever they are defined, and above the user's gtk.css, whose named colors from
        // a theming tool would otherwise hide the theme picked here (#593). With the desktop's
        // own colors this provider is empty, so that file still colors the app.
        gtk::style_context_add_provider_for_display(
            &display,
            &provider,
            gtk::STYLE_PROVIDER_PRIORITY_USER + 1,
        );
    }
    let declared = Declared::here();
    let manager = adw::StyleManager::default();
    let resolved = declared.resolve(Request {
        picked: picked(id),
        style,
        high_contrast: manager.is_high_contrast(),
    });
    report(&resolved);
    let scheme = resolved.scheme;
    let state = State {
        declared,
        picked: id.to_string(),
        style,
        resolved,
        provider,
    };
    STATE.with(|slot| *slot.borrow_mut() = Some(state));
    manager.set_color_scheme(adw_scheme(scheme));
    repaint();
    // A light/dark flip swaps which of the theme's two palettes is on.
    manager.connect_dark_notify(|_| repaint());
    manager.connect_high_contrast_notify(|_| change(|_| ()));
}

/// Switch to the theme `id`, or [`SYSTEM_ID`] for the declared one.
pub(crate) fn set(id: &str) {
    change(|state| state.picked = id.to_string());
}

/// Switch between light, dark and whichever the theme or the desktop asks for.
pub(crate) fn set_style(style: AppTheme) {
    change(|state| state.style = style);
}

/// Change what is asked for, put the outcome on screen, and tell everything that has colors
/// baked into it. Without an installed theme there is nothing to change.
fn change(edit: impl FnOnce(&mut State)) {
    let manager = adw::StyleManager::default();
    let was_dark = manager.is_dark();
    let schemes = STATE.with(|slot| {
        let mut slot = slot.borrow_mut();
        let state = slot.as_mut()?;
        edit(state);
        let resolved = state.declared.resolve(state.request());
        if resolved == state.resolved {
            return None;
        }
        report(&resolved);
        state.resolved = resolved;
        Some(state.resolved.scheme)
    });
    let Some(scheme) = schemes else {
        return;
    };
    // Runs the `notify::dark` handlers when it flips, `repaint` first among them.
    manager.set_color_scheme(adw_scheme(scheme));
    if manager.is_dark() == was_dark {
        repaint();
        WATCHERS.with(|w| w.borrow_mut().retain(|watch| watch()));
    }
}

/// Log which theme is on and why, and what was passed over on the way.
fn report(resolved: &Resolved) {
    for warning in &resolved.warnings {
        tracing::warn!("{warning}");
    }
    let dark = match resolved.scheme {
        Scheme::Hold { dark } | Scheme::Prefer { dark } => dark,
        Scheme::Desktop => true,
    };
    tracing::info!("{}", resolved.describe(dark));
}

fn adw_scheme(scheme: Scheme) -> adw::ColorScheme {
    match scheme {
        Scheme::Desktop => adw::ColorScheme::Default,
        Scheme::Prefer { dark: true } => adw::ColorScheme::PreferDark,
        Scheme::Prefer { dark: false } => adw::ColorScheme::PreferLight,
        Scheme::Hold { dark: true } => adw::ColorScheme::ForceDark,
        Scheme::Hold { dark: false } => adw::ColorScheme::ForceLight,
    }
}

/// The active theme's colors for a dark ground or a light one; none when the desktop's own
/// colors are used, and before [`install`].
pub(crate) fn tokens(dark: bool) -> Option<&'static Tokens> {
    STATE.with(|slot| slot.borrow().as_ref()?.resolved.tokens(dark))
}

/// The light and the dark palette of the theme that is on when none is picked.
pub(crate) fn automatic_pair() -> Option<(&'static Tokens, &'static Tokens)> {
    STATE.with(|slot| {
        let slot = slot.borrow();
        let state = slot.as_ref()?;
        let resolved = state.declared.resolve(Request {
            picked: None,
            ..state.request()
        });
        Some((resolved.tokens(false)?, resolved.tokens(true)?))
    })
}

/// Run `f` whenever the theme changes; it is dropped once it returns `false`, which is how a
/// widget that has since been destroyed drops out. A light/dark flip does *not* call these:
/// listeners for that already have libadwaita's own `notify::dark`.
pub(crate) fn connect_changed(f: impl Fn() -> bool + 'static) {
    WATCHERS.with(|w| w.borrow_mut().push(Box::new(f)));
}

/// Load the active palette, or nothing at all, into the provider.
fn repaint() {
    let css = tokens(adw::StyleManager::default().is_dark())
        .map(Tokens::css)
        .unwrap_or_default();
    let provider = STATE.with(|slot| slot.borrow().as_ref().map(|state| state.provider.clone()));
    if let Some(provider) = provider {
        provider.load_from_string(&css);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_card_shows_a_light_palette_beside_a_dark_one() {
        for card in &CARDS {
            let (light, dark) = card.pair().expect(card.id);
            assert_eq!(steelbore::family(light.slug).map(|f| f.dark), Some(false));
            assert_eq!(steelbore::family(dark.slug).map(|f| f.dark), Some(true));
        }
    }
}
