// SPDX-FileCopyrightText: 2026 Mohamed Hammad <Mohamed.Hammad@SpacecraftSoftware.org>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The Steelbore palettes (Steelbore Standard, section 11) as libadwaita wears them.
//!
//! The colors live in [`palettes`], generated from the canonical palette file; which palette is
//! on screen is decided in [`resolution`]. This module turns one palette into libadwaita's named
//! colors, using only colors of that palette and only pairs that are readable together.

mod palettes;
pub(super) mod resolution;

use palettes::{FAMILY, THEMES};

use crate::color::contrast_of;

/// The palette used when nothing names another.
pub(crate) const DEFAULT: &str = "steelbore";

/// The theme without colors of its own: the desktop's stay as they are.
pub(crate) const MONO: &str = "steelbore-mono";

/// The contrast normal-size text needs (WCAG 2.2, 1.4.3).
const TEXT: f64 = 4.5;

/// One theme: its lasting name and its color for each role, as `#rrggbb`.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Tokens {
    pub(crate) slug: &'static str,
    /// The canvas behind everything.
    pub(crate) background: &'static str,
    /// Raised areas. A fill, never a text color.
    pub(crate) surface: &'static str,
    /// Wells and quiet areas. A fill, never a text color.
    pub(crate) surface_alt: &'static str,
    pub(crate) foreground: &'static str,
    pub(crate) accent: &'static str,
    /// Links and structure.
    pub(crate) structure: &'static str,
    pub(crate) success: &'static str,
    pub(crate) error: &'static str,
    pub(crate) warning: &'static str,
    /// The outline of whatever has the keyboard.
    pub(crate) focus: &'static str,
    /// The edges between areas.
    pub(crate) border: &'static str,
}

/// How a palette relates to the others.
#[derive(Debug)]
pub(crate) struct Family {
    pub(crate) base: &'static str,
    /// Whether its canvas is dark.
    pub(crate) dark: bool,
    /// Its counterpart with the other kind of canvas.
    pub(crate) pair: &'static str,
    /// Its variant for color-vision deficiency, itself when it already is one.
    cvd: &'static str,
}

impl Tokens {
    /// How opaque secondary text is. Libadwaita's 55% falls to 3.2:1 on the light palettes;
    /// this stays above 4.5:1 on all of them, and high contrast hardly fades it at all.
    pub(crate) fn dim_opacity(&self) -> &'static str {
        if self.slug.ends_with("-high-contrast") {
            "0.9"
        } else {
            "0.75"
        }
    }

    /// The canvas or the body text color, whichever reads better on `fill`.
    pub(crate) fn on(&self, fill: &str) -> &'static str {
        if contrast_of(self.background, fill) >= contrast_of(self.foreground, fill) {
            self.background
        } else {
            self.foreground
        }
    }

    /// The fill of accented controls. A few palettes restrict their accent to large text and
    /// icons, because no text of theirs reads on it; those use the structure color.
    pub(crate) fn accent_fill(&self) -> &'static str {
        if contrast_of(self.on(self.accent), self.accent) >= TEXT {
            self.accent
        } else {
            self.structure
        }
    }

    /// The accent as a text color, under the same restriction.
    pub(crate) fn accent_text(&self) -> &'static str {
        let readable = [self.background, self.surface_alt]
            .iter()
            .all(|ground| contrast_of(self.accent, ground) >= TEXT);
        if readable {
            self.accent
        } else {
            self.structure
        }
    }

    /// The palette as libadwaita's named colors, and the few rules those do not reach.
    ///
    /// libadwaita derives its text colors (`accent_color` and the like) from the fills by
    /// shifting their lightness, which would leave the palette, so they are set here as well,
    /// both by name and as the variables its own stylesheet reads.
    ///
    /// Text-heavy areas (cards, popovers, the sidebar) sit on `surface-alt` and dialogs on the
    /// canvas: the status and structure colors are readable as text there on every palette,
    /// which they are not on `surface`. `shade_color` stays a translucent black: libadwaita
    /// dims and shadows with it, so an opaque color there would hide what is behind.
    pub(crate) fn css(&self) -> String {
        let accent = self.accent_fill();
        let mut css = String::new();
        let mut name = |names: &[&str], color: &str| {
            for name in names {
                css.push_str(&format!("@define-color {name} {color};"));
            }
        };
        name(
            &[
                "window_bg_color",
                "view_bg_color",
                "headerbar_backdrop_color",
                "secondary_sidebar_bg_color",
                "secondary_sidebar_backdrop_color",
                "dialog_bg_color",
                "scrollbar_outline_color",
            ],
            self.background,
        );
        name(&["headerbar_bg_color", "thumbnail_bg_color"], self.surface);
        name(
            &[
                "sidebar_bg_color",
                "sidebar_backdrop_color",
                "card_bg_color",
                "popover_bg_color",
            ],
            self.surface_alt,
        );
        name(
            &[
                "window_fg_color",
                "view_fg_color",
                "headerbar_fg_color",
                "headerbar_border_color",
                "sidebar_fg_color",
                "secondary_sidebar_fg_color",
                "card_fg_color",
                "dialog_fg_color",
                "popover_fg_color",
                "thumbnail_fg_color",
            ],
            self.foreground,
        );
        name(
            &[
                "headerbar_shade_color",
                "headerbar_darker_shade_color",
                "sidebar_border_color",
                "secondary_sidebar_border_color",
                "card_shade_color",
                "popover_shade_color",
            ],
            self.border,
        );
        name(
            &[
                "shade_color",
                "sidebar_shade_color",
                "secondary_sidebar_shade_color",
            ],
            "rgba(0, 0, 0, 0.25)",
        );

        let mut variables = String::new();
        for (role, fill, text) in [
            ("accent", accent, self.accent_text()),
            ("destructive", self.error, self.error),
            ("error", self.error, self.error),
            ("warning", self.warning, self.warning),
            ("success", self.success, self.success),
        ] {
            css.push_str(&format!(
                "@define-color {role}_bg_color {fill};@define-color {role}_fg_color {on};\
                 @define-color {role}_color {text};",
                on = self.on(fill),
            ));
            variables.push_str(&format!("--{role}-color: {text};"));
        }
        css.push_str(&format!(
            ":root {{{variables}--dim-opacity: {dim};}}\
             *:focus-visible {{outline-color: {focus};}}\
             popover > contents, list.boxed-list {{border: 1px solid {border};}}\
             .mail-split > separator {{background-color: {border};\
             border: none;box-shadow: none;outline: none;}}",
            dim = self.dim_opacity(),
            focus = self.focus,
            border = self.border,
        ));
        if accent != self.accent {
            // Nothing is written on these, so the accent itself may fill them.
            css.push_str(&format!(
                "switch:checked, progressbar > trough > progress, .rail-edge-marker \
                 {{background-color: {};}}",
                self.accent,
            ));
        }
        css
    }
}

/// The colors of the theme `slug`; none for [`MONO`] and for a name no theme has.
pub(crate) fn tokens(slug: &str) -> Option<&'static Tokens> {
    THEMES.iter().find(|theme| theme.slug == slug)
}

/// How the palette `base` relates to the others.
pub(crate) fn family(base: &str) -> Option<&'static Family> {
    FAMILY.iter().find(|family| family.base == base)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_palette_has_a_theme_a_sibling_and_a_counterpart_of_the_other_polarity() {
        for one in &FAMILY {
            assert!(tokens(one.base).is_some(), "{}", one.base);
            assert!(tokens(one.cvd).is_some(), "{}", one.cvd);
            assert_eq!(
                family(one.pair).map(|pair| pair.dark),
                Some(!one.dark),
                "{}",
                one.base
            );
        }
        assert!(tokens(DEFAULT).is_some());
    }

    #[test]
    fn a_dark_palette_has_a_dark_canvas() {
        for one in &FAMILY {
            let theme = tokens(one.base).expect("a theme");
            let white = contrast_of(theme.background, "#ffffff");
            let black = contrast_of(theme.background, "#000000");
            assert_eq!(white > black, one.dark, "{}", one.base);
        }
    }

    #[test]
    fn text_reads_on_every_fill_and_ground_it_is_used_on() {
        for theme in &THEMES {
            for fill in [
                theme.accent_fill(),
                theme.error,
                theme.warning,
                theme.success,
            ] {
                assert!(
                    contrast_of(theme.on(fill), fill) >= TEXT,
                    "{} {fill}",
                    theme.slug
                );
            }
            for ground in [theme.background, theme.surface_alt] {
                for text in [
                    theme.foreground,
                    theme.accent_text(),
                    theme.structure,
                    theme.success,
                    theme.error,
                    theme.warning,
                ] {
                    assert!(contrast_of(text, ground) >= TEXT, "{} {text}", theme.slug);
                }
                for edge in [theme.focus, theme.border] {
                    assert!(contrast_of(edge, ground) >= 2.995, "{} {edge}", theme.slug);
                }
            }
            assert!(
                contrast_of(theme.foreground, theme.surface) >= TEXT,
                "{}",
                theme.slug
            );
        }
    }

    #[test]
    fn secondary_text_reads_once_faded() {
        for theme in &THEMES {
            let opacity: f64 = theme.dim_opacity().parse().unwrap();
            for ground in [theme.background, theme.surface, theme.surface_alt] {
                let channel = |hex: &str, at: usize| {
                    f64::from(u8::from_str_radix(&hex[at..at + 2], 16).unwrap())
                };
                let mixed = [1, 3, 5].map(|at| {
                    let (text, under) = (channel(theme.foreground, at), channel(ground, at));
                    (text * opacity + under * (1.0 - opacity)).round() as u8
                });
                let faded = format!("#{:02x}{:02x}{:02x}", mixed[0], mixed[1], mixed[2]);
                assert!(
                    contrast_of(&faded, ground) >= TEXT,
                    "{} {ground}",
                    theme.slug
                );
            }
        }
    }

    #[test]
    fn the_stylesheet_uses_only_the_palettes_own_colors() {
        for theme in &THEMES {
            let own = [
                theme.background,
                theme.surface,
                theme.surface_alt,
                theme.foreground,
                theme.accent,
                theme.structure,
                theme.success,
                theme.error,
                theme.warning,
                theme.focus,
                theme.border,
            ];
            for color in theme.css().split('#').skip(1) {
                let color = format!("#{}", &color[..6]);
                assert!(own.contains(&color.as_str()), "{} {color}", theme.slug);
            }
        }
    }
}
