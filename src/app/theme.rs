//! The app's look outside the mail: light or dark, the colors that follow
//! the light/dark flip, and reduced motion. The icon theme is in
//! [`crate::desktop::icon_theme`].

use adw::prelude::*;

use crate::desktop::theme;

/// Styles that branch on the color scheme, which static CSS cannot do: a
/// dedicated provider (above the static stylesheet's priority) carries the
/// scheme-dependent values and reloads whenever the scheme flips.
///
/// - The message list's selection pill: the alpha that reads right on dark is
///   heavy on a light ground, so light mode runs 25% lighter.
/// - The attachment type icons' palette step (#651).
/// - The account rail's marker of the item on screen: the text color on
///   dark, the desktop's accent on light, where the dark text color reads
///   as a smudge.
/// - The composer's ground: the reader's deeper page shade, read from the
///   live theme (#148) rather than the stock GNOME values, so a custom theme
///   carries through to the composer like it does to the reader.
///
/// `window` is only where the theme's named colors are read from.
pub(super) fn install_scheme_css(window: &impl IsA<gtk::Widget>) {
    let provider = gtk::CssProvider::new();
    if let Some(display) = gtk::gdk::Display::default() {
        gtk::style_context_add_provider_for_display(
            &display,
            &provider,
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION + 1,
        );
    }
    let window = window.clone().upcast::<gtk::Widget>();
    let apply = move |provider: &gtk::CssProvider, dark: bool| {
        // The selection is the accent itself at full saturation, with the
        // accent's own foreground on it, while the list holds the keyboard. A
        // click into the reader hands focus straight back to the list, so
        // that is nearly always; when something else really has it (the
        // composer, a search entry, or focus lost in a rebuild) the row
        // turns grey, as a sidebar's does, so it is plain that the list's
        // keys will not reach it (#274). An inactive window keeps the
        // accent: focus is not lost, the window is just behind another.
        // The conversation chip goes back to its grey pill there, and a tag
        // keeps the text color picked for its fill: the white chip and the
        // window's text color left the count white on white.
        let marker = if dark { "currentColor" } else { "@accent_bg_color" };
        // The compose surface sits on the reader's deeper page ground — the
        // same shade the threaded cards float on, as the theme defines it.
        let (_, page, _) = crate::ui::message_view::theme_grounds_for(&window, dark);
        provider.load_from_string(&format!(
            ".message-list > row:selected .message-row, \
             .message-list > row:selected:hover .message-row, \
             .message-list > row:selected:active .message-row {{ \
               background-color: @accent_bg_color; color: @accent_fg_color; }}\
             .message-list:not(:focus-within):not(:backdrop) > row:selected .message-row, \
             .message-list:not(:focus-within):not(:backdrop) > row:selected:hover .message-row, \
             .message-list:not(:focus-within):not(:backdrop) > row:selected:active .message-row {{ \
               background-color: alpha(@window_fg_color, 0.14); color: @window_fg_color; }}\
             .message-list:not(:focus-within):not(:backdrop) > row:selected .message-row label:not(.tag-chip) {{ \
               color: @window_fg_color; }}\
             .message-list:not(:focus-within):not(:backdrop) > row:selected .message-row .unread-dot {{ \
               background: @accent_bg_color; }}\
             .message-list:not(:focus-within):not(:backdrop) > row:selected .message-row .thread-chip {{ \
               background: alpha(@window_fg_color, 0.1); }}\
             .message-list:not(:focus-within):not(:backdrop) > row:selected .message-row .thread-chip image {{ \
               color: @window_fg_color; }}\
             .message-list:not(:focus-within):not(:backdrop) > row:selected .row-hover-actions button:not(.star-active) {{ \
               color: @window_fg_color; }}\
             .rail-edge-marker {{ background-color: {marker}; }}\
             .inline-compose-surface, .compose-pane {{ background-color: {page}; }}\
             .reader-split > separator {{ background-color: {page}; }}\
             {ftype}",
            ftype = crate::ui::thumbnails::ftype_css(dark),
        ));
    };
    let style = adw::StyleManager::default();
    apply(&provider, style.is_dark());
    // A theme change moves the same colors without any scheme flip. The colors
    // are read a main-loop pass later, as on a flip below.
    theme::connect_changed({
        let provider = provider.clone();
        let apply = apply.clone();
        move || {
            let provider = provider.clone();
            let apply = apply.clone();
            gtk::glib::idle_add_local_once(move || {
                apply(&provider, adw::StyleManager::default().is_dark());
            });
            true
        }
    });
    style.connect_dark_notify(move |sm| {
        // The theme's named colors are re-resolved after this signal, not
        // before it: read them now and the lookup answers for the scheme
        // just left (a light-grey composer in dark mode). Apply once the
        // main loop comes round, as the reader does through its own message.
        let dark = sm.is_dark();
        let provider = provider.clone();
        let apply = apply.clone();
        gtk::glib::idle_add_local_once(move || apply(&provider, dark));
    });
}

/// GNOME Shell turns animations off in every app while a remote desktop
/// session is on, to spare the connection; that is not the person asking
/// for less motion. Where the app can read GNOME's own Reduce Animation
/// switch (through dconf, which the Flatpak has no access to), Hylki's
/// animations follow that switch instead, now and whenever it changes.
pub(super) fn follow_motion_setting() {
    use gtk::gio;
    if gio::SettingsBackend::default().type_().name() != "DConfSettingsBackend" {
        return;
    }
    let readable = gio::SettingsSchemaSource::default()
        .and_then(|s| s.lookup("org.gnome.desktop.interface", true))
        .is_some_and(|s| s.has_key("enable-animations"));
    let Some(gtk_settings) = gtk::Settings::default().filter(|_| readable) else {
        return;
    };
    // The binding holds the settings object for as long as GTK's lives.
    gio::Settings::new("org.gnome.desktop.interface")
        .bind("enable-animations", &gtk_settings, "gtk-enable-animations")
        .flags(gio::SettingsBindFlags::GET)
        .build();
}

/// Whether things on screen should move (see [`follow_motion_setting`]).
pub(super) fn motion_wanted() -> bool {
    gtk::Settings::default().is_some_and(|s| s.is_gtk_enable_animations())
}
