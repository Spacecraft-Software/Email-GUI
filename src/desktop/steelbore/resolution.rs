// SPDX-FileCopyrightText: 2026 Mohamed Hammad <Mohamed.Hammad@SpacecraftSoftware.org>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Which theme to draw with (Steelbore Standard, section 11.6.3).
//!
//! First a palette: the one picked in Settings, else the user's declaration, `$SPACECRAFT_THEME`,
//! the system's declaration, the desktop's light or dark preference, or the default. Then a
//! variant of it, for `$NO_COLOR`, color-vision deficiency or high contrast. A name no theme has
//! is passed over with a warning.

use std::fmt::{self, Display, Formatter};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::{env, fs};

use serde::Deserialize;

use super::palettes::FAMILY;
use super::{family, tokens, Family, Tokens, DEFAULT, MONO};
use crate::config::AppTheme;

/// The system's declaration.
const SYSTEM_FILE: &str = "/etc/steelbore/theme.toml";

/// The user's declaration, in the configuration directory.
const USER_FILE: &str = "steelbore/theme.toml";

/// What a high-contrast variant's name ends in.
const HIGH_CONTRAST: &str = "-high-contrast";

/// What the machine and the user say about themes outside the app. Nothing by default.
#[derive(Clone, Debug, Default)]
pub(crate) struct Declared {
    user: Declaration,
    /// `$SPACECRAFT_THEME`.
    environment: Option<String>,
    system: Declaration,
    /// Whether `$NO_COLOR` is set.
    no_color: bool,
    /// Whether `$SPACECRAFT_A11Y` asks for the accessible mode.
    accessible: bool,
    /// The declarations that could not be read, and why.
    unread: Vec<String>,
}

/// A declaration file.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
struct DeclarationFile {
    theme: Declaration,
    #[serde(rename = "meta")]
    _meta: Meta,
}

/// What a declaration file can say about the theme.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields, default)]
struct Declaration {
    /// The theme to use.
    active: Option<String>,
    /// The theme for a dark desktop.
    dark: Option<String>,
    /// The theme for a light desktop.
    light: Option<String>,
    /// Whether the desktop's light or dark preference counts.
    follow_color_scheme: Option<bool>,
    high_contrast: Option<bool>,
    /// Whether to use the variant for color-vision deficiency.
    cvd: Option<bool>,
}

/// What a declaration file can say about itself.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
struct Meta {
    #[serde(rename = "standard")]
    _standard: Option<String>,
    #[serde(rename = "source")]
    _source: Option<String>,
}

/// What is asked for in the app and by the desktop.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Request<'a> {
    /// The theme picked in Settings.
    pub(crate) picked: Option<&'a str>,
    /// The Style setting.
    pub(crate) style: AppTheme,
    /// Whether the desktop asks for high contrast.
    pub(crate) high_contrast: bool,
}

/// The theme to draw with, and why it is that one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Resolved {
    /// The theme for a light window, and for a dark one.
    light: &'static str,
    dark: &'static str,
    /// Which of the two the window is.
    pub(crate) scheme: Scheme,
    source: Source,
    overlay: Overlay,
    /// What was passed over or could not be read.
    pub(crate) warnings: Vec<String>,
}

/// Who decides between light and dark.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Scheme {
    /// The desktop, as it does for any app.
    Desktop,
    /// The desktop when it has a preference, else this.
    Prefer { dark: bool },
    /// The theme or the Style setting.
    Hold { dark: bool },
}

/// What can name a palette, the strongest first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Source {
    Picked,
    User,
    Environment,
    System,
    /// Nothing else: the default palette, by the desktop's preference.
    Default,
}

/// What can ask for a variant of a palette, the strongest first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Overlay {
    /// The palette was named as that variant.
    Pinned(Variant),
    NoColor,
    /// Color-vision deficiency, or high contrast, or both.
    Asked(Variant),
    None,
}

/// A reading of a palette.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Variant {
    cvd: bool,
    high_contrast: bool,
}

impl Declared {
    /// Reads the declarations and the environment. One that cannot be read is left out, with a
    /// warning.
    pub(crate) fn here() -> Self {
        let mut unread = Vec::new();
        let mut declaration = |path: Option<PathBuf>| {
            let found = path.map_or_else(|| Ok(Declaration::default()), |path| read(&path));
            found.unwrap_or_else(|error| {
                unread.push(error);
                Declaration::default()
            })
        };
        let sandboxed = set("FLATPAK_ID").is_some();
        let user = declaration(user_file(sandboxed, set));
        let system = declaration(Some(system_file(sandboxed)));
        Self {
            user,
            environment: set("SPACECRAFT_THEME"),
            system,
            no_color: set("NO_COLOR").is_some(),
            accessible: set("SPACECRAFT_A11Y").is_some_and(|v| v != "0" && v != "false"),
            unread,
        }
    }

    /// The theme to draw with.
    pub(crate) fn resolve(&self, request: Request<'_>) -> Resolved {
        let mut warnings = self.unread.clone();
        let (slug, source) = self.palette(request.picked, &mut warnings);
        let read = reading_of(slug);
        let (base, named) = read.unwrap_or((default_family(), Variant::PLAIN));

        // The system declares a palette for everyone; only the user pins a variant. The theme
        // without colors is no variant of a palette, so anyone can name it.
        let colorless = read.is_none();
        let overlay = if colorless {
            Overlay::Pinned(Variant::PLAIN)
        } else if source != Source::System && named != Variant::PLAIN {
            Overlay::Pinned(named)
        } else {
            self.overlay(request.high_contrast)
        };
        if overlay == Overlay::NoColor || colorless {
            return Resolved {
                light: MONO,
                dark: MONO,
                scheme: match request.style {
                    AppTheme::System => Scheme::Desktop,
                    AppTheme::Light => Scheme::Hold { dark: false },
                    AppTheme::Dark => Scheme::Hold { dark: true },
                },
                source,
                overlay,
                warnings,
            };
        }

        let variant = match overlay {
            Overlay::Pinned(variant) | Overlay::Asked(variant) => variant,
            Overlay::NoColor | Overlay::None => Variant::PLAIN,
        };
        let follows = self
            .user
            .follow_color_scheme
            .or(self.system.follow_color_scheme);
        let scheme = match (request.style, source, follows.unwrap_or(true)) {
            (AppTheme::Light, ..) => Scheme::Hold { dark: false },
            (AppTheme::Dark, ..) => Scheme::Hold { dark: true },
            (AppTheme::System, Source::Picked | Source::Default, true) => {
                Scheme::Prefer { dark: base.dark }
            }
            (AppTheme::System, ..) => Scheme::Hold { dark: base.dark },
        };
        let member = |dark: bool, warnings: &mut Vec<String>| {
            let declared = (source != Source::Picked && source != Source::Default)
                || (source == Source::Default && follows != Some(false));
            let own = (base.dark == dark && source != Source::Default).then_some(base);
            let found = own
                .or_else(|| self.member(dark, warnings).filter(|_| declared))
                .unwrap_or_else(|| {
                    if base.dark == dark {
                        base
                    } else {
                        family(base.pair).unwrap_or(base)
                    }
                });
            variant.of(found)
        };
        Resolved {
            light: member(false, &mut warnings),
            dark: member(true, &mut warnings),
            scheme,
            source,
            overlay,
            warnings,
        }
    }

    /// The strongest source that names a theme there is, and that theme.
    fn palette(&self, picked: Option<&str>, warnings: &mut Vec<String>) -> (&'static str, Source) {
        let sources = [
            (Source::Picked, picked),
            (Source::User, self.user.active.as_deref()),
            (Source::Environment, self.environment.as_deref()),
            (Source::System, self.system.active.as_deref()),
        ];
        for (source, slug) in sources {
            let Some(slug) = slug else { continue };
            if let Some(found) = registered(slug) {
                return (found, source);
            }
            warnings.push(format!("no theme is called {slug:?}, named by {source}"));
        }
        (DEFAULT, Source::Default)
    }

    /// The palette declared for a dark desktop, or for a light one, by the strongest source that
    /// names a fitting one.
    fn member(&self, dark: bool, warnings: &mut Vec<String>) -> Option<&'static Family> {
        let (key, slugs) = if dark {
            ("dark", [&self.user.dark, &self.system.dark])
        } else {
            ("light", [&self.user.light, &self.system.light])
        };
        for slug in slugs.into_iter().flatten() {
            let found = reading_of(slug)
                .map(|(base, _)| base)
                .filter(|base| base.dark == dark);
            if found.is_some() {
                return found;
            }
            warnings.push(format!(
                "{slug:?} is not a {key} theme, declared as the {key} one"
            ));
        }
        None
    }

    /// The strongest reason there is for a variant.
    fn overlay(&self, desktop_contrast: bool) -> Overlay {
        let either = |user: Option<bool>, system: Option<bool>| user.or(system) == Some(true);
        let wanted = Variant {
            cvd: either(self.user.cvd, self.system.cvd),
            high_contrast: self.accessible
                || desktop_contrast
                || either(self.user.high_contrast, self.system.high_contrast),
        };
        match (self.no_color, wanted) {
            (true, _) => Overlay::NoColor,
            (false, Variant::PLAIN) => Overlay::None,
            (false, wanted) => Overlay::Asked(wanted),
        }
    }
}

impl Variant {
    /// The palette as it is.
    const PLAIN: Self = Self {
        cvd: false,
        high_contrast: false,
    };

    /// This reading of a palette, or the palette as it is when it has none.
    fn of(self, base: &'static Family) -> &'static str {
        let sibling = if self.cvd { base.cvd } else { base.base };
        let wanted = if self.high_contrast {
            format!("{sibling}{HIGH_CONTRAST}")
        } else {
            sibling.to_owned()
        };
        registered(&wanted).unwrap_or(base.base)
    }
}

impl Resolved {
    /// The name of the theme for a dark window, or for a light one.
    pub(crate) fn slug(&self, dark: bool) -> &'static str {
        if dark {
            self.dark
        } else {
            self.light
        }
    }

    /// Its colors; none when the desktop's own are used.
    pub(crate) fn tokens(&self, dark: bool) -> Option<&'static Tokens> {
        tokens(self.slug(dark))
    }

    /// What is on screen and why, for the log.
    pub(crate) fn describe(&self, dark: bool) -> String {
        let why = match self.overlay {
            Overlay::Pinned(_) => ", named as that variant",
            Overlay::NoColor => ", without colors of its own for NO_COLOR",
            Overlay::Asked(Variant {
                cvd: true,
                high_contrast: true,
            }) => ", for color-vision deficiency and high contrast",
            Overlay::Asked(Variant { cvd: true, .. }) => ", for color-vision deficiency",
            Overlay::Asked(_) => ", for high contrast",
            Overlay::None => "",
        };
        format!("theme {}, from {}{why}", self.slug(dark), self.source)
    }
}

impl Display for Source {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Picked => "Settings",
            Self::User => "the user's steelbore/theme.toml",
            Self::Environment => "SPACECRAFT_THEME",
            Self::System => SYSTEM_FILE,
            Self::Default => "the default",
        })
    }
}

/// The theme called `slug`, by its lasting name.
fn registered(slug: &str) -> Option<&'static str> {
    if slug == MONO {
        return Some(MONO);
    }
    tokens(slug).map(|theme| theme.slug)
}

/// The default palette.
fn default_family() -> &'static Family {
    family(DEFAULT).unwrap_or(&FAMILY[0])
}

/// The palette `slug` is a reading of, and which; none for [`MONO`] and unknown names.
fn reading_of(slug: &str) -> Option<(&'static Family, Variant)> {
    let plain = slug.strip_suffix(HIGH_CONTRAST).unwrap_or(slug);
    let high_contrast = plain != slug;
    // A palette made for color-vision deficiency is its own sibling, and plain.
    let as_base = family(plain).map(|base| (base, false));
    let as_sibling = || {
        FAMILY
            .iter()
            .find(|one| one.cvd == plain)
            .map(|base| (base, true))
    };
    let (base, cvd) = as_base.or_else(as_sibling)?;
    Some((base, Variant { cvd, high_contrast }))
}

/// The variable `name`, unless it is empty.
fn set(name: &str) -> Option<String> {
    env::var(name).ok().filter(|value| !value.is_empty())
}

/// Where the system's declaration would be. Inside Flatpak that is the host's, which can only be
/// seen when the user grants the app `host-etc`.
fn system_file(sandboxed: bool) -> PathBuf {
    let host = if sandboxed { "/run/host" } else { "" };
    format!("{host}{SYSTEM_FILE}").into()
}

/// Where the user's declaration would be, going by the variables `set` gives.
fn user_file(sandboxed: bool, set: impl Fn(&str) -> Option<String>) -> Option<PathBuf> {
    // Inside Flatpak, XDG_CONFIG_HOME is the app's own. The host's has another name, and is only
    // there when the host sets it.
    let configured = set(if sandboxed {
        "HOST_XDG_CONFIG_HOME"
    } else {
        "XDG_CONFIG_HOME"
    });
    let directory = configured
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .or_else(|| Some(PathBuf::from(set("HOME")?).join(".config")))?;
    Some(directory.join(USER_FILE))
}

/// The declaration at `path`, an empty one when there is no such file.
fn read(path: &Path) -> Result<Declaration, String> {
    let text = match fs::read_to_string(path) {
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Declaration::default()),
        read => read.map_err(|error| format!("cannot read {}: {error}", path.display()))?,
    };
    parse(&text).map_err(|error| format!("ignored {}: {error}", path.display()))
}

/// What the text of a declaration file declares.
fn parse(text: &str) -> Result<Declaration, toml::de::Error> {
    toml::from_str::<DeclarationFile>(text).map(|file| file.theme)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A declaration of `active`.
    fn active(slug: &str) -> Declaration {
        Declaration {
            active: Some(slug.to_owned()),
            ..Declaration::default()
        }
    }

    /// Three different palettes from the three places outside the app.
    fn declared() -> Declared {
        Declared {
            user: active("tokyonight"),
            environment: Some("steelbore-blue".to_owned()),
            system: active("steelbore-green"),
            ..Declared::default()
        }
    }

    /// `slug` picked in Settings, with the Style setting `style`.
    fn pick(slug: &str, style: AppTheme) -> Request<'_> {
        Request {
            picked: Some(slug),
            style,
            high_contrast: false,
        }
    }

    #[test]
    fn each_source_gives_way_to_the_one_before_it() {
        let mut declared = declared();
        let nothing = Request::default();
        let mut found = vec![
            declared
                .resolve(pick("steelbore-magnetar", AppTheme::System))
                .dark,
        ];
        found.push(declared.resolve(nothing).dark);
        declared.user = Declaration::default();
        found.push(declared.resolve(nothing).dark);
        declared.environment = None;
        found.push(declared.resolve(nothing).dark);
        declared.system = Declaration::default();
        found.push(declared.resolve(nothing).dark);

        assert_eq!(
            found,
            [
                "steelbore-magnetar",
                "tokyonight",
                "steelbore-blue",
                "steelbore-green",
                "steelbore"
            ]
        );
    }

    #[test]
    fn a_name_no_theme_has_is_passed_over_with_a_warning() {
        let resolved = declared().resolve(pick("midnight", AppTheme::System));

        assert_eq!(resolved.dark, "tokyonight");
        assert_eq!(
            resolved.warnings,
            ["no theme is called \"midnight\", named by Settings"]
        );
    }

    #[test]
    fn a_declared_theme_holds_its_own_polarity_whatever_the_desktop_prefers() {
        let light = Declared {
            user: active("tokyonight-light"),
            ..Declared::default()
        };

        assert_eq!(
            declared().resolve(Request::default()).scheme,
            Scheme::Hold { dark: true }
        );
        assert_eq!(
            light.resolve(Request::default()).scheme,
            Scheme::Hold { dark: false }
        );
    }

    #[test]
    fn without_a_declaration_the_desktop_decides_unless_told_not_to() {
        let mut declared = Declared::default();
        let resolved = declared.resolve(Request::default());
        assert_eq!(resolved.scheme, Scheme::Prefer { dark: true });
        assert_eq!(
            (resolved.light, resolved.dark),
            ("steelbore-dawn", "steelbore")
        );

        declared.system.follow_color_scheme = Some(false);
        let resolved = declared.resolve(Request::default());
        assert_eq!(resolved.scheme, Scheme::Hold { dark: true });
        assert_eq!(resolved.dark, "steelbore");
    }

    #[test]
    fn the_style_setting_picks_the_member_of_the_pair() {
        let mut declared = declared();
        let picked = declared.resolve(pick("steelbore-blue", AppTheme::Light));
        assert_eq!(picked.scheme, Scheme::Hold { dark: false });
        assert_eq!(
            (picked.light, picked.dark),
            ("steelbore-blue-light", "steelbore-blue")
        );

        declared.system.light = Some("steelbore-navywhite".to_owned());
        let light = Request {
            style: AppTheme::Light,
            ..Request::default()
        };
        assert_eq!(declared.resolve(light).light, "steelbore-navywhite");
        // The declared pair is not the picked theme's.
        let picked = declared.resolve(pick("steelbore-blue", AppTheme::Light));
        assert_eq!(picked.light, "steelbore-blue-light");
    }

    #[test]
    fn a_member_of_the_wrong_polarity_is_passed_over() {
        let mut declared = declared();
        declared.user.light = Some("steelbore".to_owned());
        let resolved = declared.resolve(Request::default());

        assert_eq!(resolved.light, "tokyonight-light");
        assert_eq!(resolved.warnings.len(), 1);
    }

    #[test]
    fn a_mistaken_member_gives_way_to_the_systems() {
        let mut declared = Declared::default();
        declared.user.light = Some("missing".to_owned());
        declared.system.light = Some("steelbore-navywhite".to_owned());

        let resolved = declared.resolve(Request::default());

        assert_eq!(resolved.light, "steelbore-navywhite");
        assert_eq!(resolved.warnings.len(), 1);
    }

    #[test]
    fn the_system_can_declare_the_desktops_own_colors() {
        let declared = Declared {
            system: active(MONO),
            ..Declared::default()
        };
        let resolved = declared.resolve(Request::default());
        assert_eq!((resolved.light, resolved.dark), (MONO, MONO));
        assert_eq!(resolved.source, Source::System);
    }

    #[test]
    fn a_sandboxed_app_reads_the_hosts_declarations() {
        let of = |sandboxed, vars: &[(&str, &str)]| {
            user_file(sandboxed, |name| {
                let found = vars.iter().find(|(key, _)| *key == name);
                found.map(|(_, value)| (*value).to_owned())
            })
        };
        let own = ("XDG_CONFIG_HOME", "/h/.var/app/x/config");
        let host = ("HOST_XDG_CONFIG_HOME", "/h/conf");
        let home = ("HOME", "/h");
        let at = |directory: &str| Some(Path::new(directory).join(USER_FILE));

        assert_eq!(of(true, &[own, home]), at("/h/.config"));
        assert_eq!(of(true, &[own, home, host]), at("/h/conf"));
        assert_eq!(of(false, &[own, home]), at("/h/.var/app/x/config"));
        assert_eq!(of(false, &[home]), at("/h/.config"));
        assert_eq!(system_file(false), Path::new(SYSTEM_FILE));
        assert_eq!(
            system_file(true),
            Path::new("/run/host/etc/steelbore/theme.toml")
        );
    }

    #[test]
    fn a_signal_picks_a_variant_of_the_same_palette() {
        for (high_contrast, cvd, accessible, desktop, expected) in [
            (Some(true), None, false, false, "tokyonight-high-contrast"),
            (None, None, true, false, "tokyonight-high-contrast"),
            (None, None, false, true, "tokyonight-high-contrast"),
            (None, Some(true), false, false, "tokyonight-cvd"),
            (
                Some(true),
                Some(true),
                false,
                false,
                "tokyonight-cvd-high-contrast",
            ),
            (Some(false), Some(false), false, false, "tokyonight"),
        ] {
            let declared = Declared {
                user: active("tokyonight"),
                system: Declaration {
                    high_contrast,
                    cvd,
                    ..active("steelbore")
                },
                accessible,
                ..Declared::default()
            };
            let request = Request {
                high_contrast: desktop,
                ..Request::default()
            };

            assert_eq!(declared.resolve(request).dark, expected);
        }
    }

    #[test]
    fn no_color_outranks_the_other_signals_but_not_a_variant_named_outright() {
        let mut declared = Declared {
            no_color: true,
            ..Declared::default()
        };
        declared.system.cvd = Some(true);

        let plain = declared.resolve(pick("steelbore-blue", AppTheme::System));
        assert_eq!((plain.dark, plain.scheme), (MONO, Scheme::Desktop));
        let pinned = declared.resolve(pick("steelbore-blue-cvd", AppTheme::System));
        assert_eq!(
            (pinned.light, pinned.dark),
            ("steelbore-blue-light-cvd", "steelbore-blue-cvd")
        );
    }

    #[test]
    fn the_desktops_own_colors_can_be_picked() {
        let resolved = declared().resolve(pick(MONO, AppTheme::Dark));

        assert_eq!(resolved.tokens(true), None);
        assert_eq!(resolved.scheme, Scheme::Hold { dark: true });
    }

    #[test]
    fn the_system_declares_a_palette_but_pins_no_variant() {
        let mut declared = Declared {
            system: active("steelbore-blue-high-contrast"),
            ..Declared::default()
        };
        assert_eq!(declared.resolve(Request::default()).dark, "steelbore-blue");

        declared.user = active("steelbore-blue-high-contrast");
        assert_eq!(
            declared.resolve(Request::default()).dark,
            "steelbore-blue-high-contrast"
        );
    }

    #[test]
    fn a_palette_made_for_color_vision_deficiency_is_its_own_variant() {
        let mut declared = Declared {
            user: active("steelbore-umbra-cvd"),
            ..Declared::default()
        };
        declared.user.cvd = Some(true);

        assert_eq!(
            declared.resolve(Request::default()).dark,
            "steelbore-umbra-cvd"
        );
    }

    #[test]
    fn the_report_says_what_decided() {
        let declared = Declared {
            environment: Some("steelbore-hanzosteel".to_owned()),
            accessible: true,
            ..Declared::default()
        };

        assert_eq!(
            declared.resolve(Request::default()).describe(true),
            "theme steelbore-hanzosteel-high-contrast, from SPACECRAFT_THEME, for high contrast"
        );
    }

    #[test]
    fn a_declaration_is_read_as_the_system_writes_it() {
        let declaration = parse(
            "[theme]\nactive = \"tokyonight\"\ndark = \"tokyonight\"\nlight = \"tokyonight-light\"\n\
             follow-color-scheme = true\nhigh-contrast = false\n\
             [meta]\nstandard = \"11.6\"\nsource = \"bravais\"\n",
        )
        .expect("a declaration");

        assert_eq!(declaration.active.as_deref(), Some("tokyonight"));
        assert_eq!(declaration.light.as_deref(), Some("tokyonight-light"));
        assert_eq!(declaration.follow_color_scheme, Some(true));
    }

    #[test]
    fn a_missing_declaration_declares_nothing_and_a_mistaken_one_is_an_error() {
        let missing = read(Path::new("/nonexistent/steelbore/theme.toml"));

        assert!(missing.expect("nothing").active.is_none());
        assert!(parse("[theme]\nactiv = \"tokyonight\"\n").is_err());
    }
}
