# Licence and third-party notices

Hylki is free software licensed under the **GNU Affero General Public License
v3.0 or later** ([AGPL-3.0-or-later](../LICENSE)). The full text is in
[LICENSE](../LICENSE) at the top of the repository.

Contributions ship under the same licence; there is no CLA
([CONTRIBUTING.md](CONTRIBUTING.md)).

Email-GUI is a hard fork of Hylki under the same license. [REUSE.toml](../REUSE.toml)
records the license of every file, and the texts are in `LICENSES/`.

## Icons

The symbolic icons in `resources/icons/` are bundled unmodified, except Hylki's own:

- most come from the [Adwaita icon theme](https://gitlab.gnome.org/GNOME/adwaita-icon-theme),
  under the LGPL 3.0 or, at your option, CC BY-SA 3.0;
- those named `adw-*` come from [libadwaita](https://gitlab.gnome.org/GNOME/libadwaita), and a
  few others from [GTK](https://gitlab.gnome.org/GNOME/gtk), both LGPL-2.1-or-later;
- `mail-inbox`, `mail-archive`, `verified-checkmark` and `puzzle-piece` come from GNOME's
  [icon-development-kit](https://gitlab.gnome.org/Teams/Design/icon-development-kit), under CC0;
- a file that names CC0 as its own license is recorded that way, whichever project it came with;
- the rest are recorded as Hylki's own, for want of another source.

The app icon was drawn on GNOME's icon template (CC BY-SA 4.0).

`resources/protocols/gtk-shell.xml` also comes from GTK.

## Trademarks

The Nextcloud, ownCloud, OpenCloud, OneDrive, Dropbox and Seafile marks shown
in Settings are trademarks of their owners, used only to identify those
services, and are not covered by that licence (see
[data/brands/README.md](../data/brands/README.md)). Hylki is not affiliated with
or endorsed by any of them. The same goes for the bundled sender logos that
can fill a sender's avatar: they come from
[gilbarbara/logos](https://github.com/gilbarbara/logos) (MIT) and
[Simple Icons](https://simpleicons.org) (CC0), remain their owners' marks, and
are listed with their sources in [data/logos/README.md](../data/logos/README.md).

## Plain emoji

Plain emoji (a smart folder's **Plain Emoji** switch) are drawn with
[Noto Emoji](https://github.com/googlefonts/noto-emoji), © 2013 Google LLC,
under the SIL Open Font License 1.1, unmodified; the licence is in
[data/fonts/NotoEmoji-OFL.txt](../data/fonts/NotoEmoji-OFL.txt).

## New-mail sounds

The built-in new-mail sounds (Click, Hum, String and Swing) are GNOME's alert
sounds from [GNOME Settings](https://gitlab.gnome.org/GNOME/gnome-control-center)
(GPL-2.0-or-later), unmodified; see
[data/sounds/README.md](../data/sounds/README.md).

## Appearance themes

The appearance themes are the Steelbore palette family (GPL-3.0-or-later,
© 2026 Mohamed Hammad), read from the `steelbore-color-palette` skill in
[Construct](https://github.com/Spacecraft-Software/Construct) by
`tools/gen-themes.py` and mapped onto libadwaita's color roles in
`src/desktop/steelbore.rs`.

## SQLCipher

The mail cache's encryption (Settings → Privacy → Encrypt stored mail) is
[SQLCipher](https://www.zetetic.net/sqlcipher/), built into Hylki from the
copy the `rusqlite` crate bundles, under this licence:

```text
Copyright (c) 2008-2020 Zetetic LLC
All rights reserved.

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are met:
    * Redistributions of source code must retain the above copyright
      notice, this list of conditions and the following disclaimer.
    * Redistributions in binary form must reproduce the above copyright
      notice, this list of conditions and the following disclaimer in the
      documentation and/or other materials provided with the distribution.
    * Neither the name of the ZETETIC LLC nor the
      names of its contributors may be used to endorse or promote products
      derived from this software without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY ZETETIC LLC ''AS IS'' AND ANY
EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE IMPLIED
WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE
DISCLAIMED. IN NO EVENT SHALL ZETETIC LLC BE LIABLE FOR ANY
DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES
(INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES;
LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND
ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
(INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE OF THIS
SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
```

## Verification codes

How Hylki recognizes a verification code in new mail
(`src/mail/verification_code.rs`) is adapted from
[Vericode for Thunderbird](https://github.com/shiquda/thunderbird-vericode)
by shiquda: its keyword lists, the patterns that bind a value to a label and
those that rule an order number, a postcode or a date out. It was ported to
Rust and extended with German, French, Spanish, Italian and Dutch labels. The
original is under this licence:

```text
MIT License

Copyright (c) 2025 shiquda

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

## Grammar checkers

Hylki does not ship a grammar checker. When asked to in Settings, it
downloads one from its publisher: [Harper](https://github.com/Automattic/harper)
(Apache-2.0), or [LanguageTool](https://languagetool.org) (LGPL-2.1-or-later)
with the [Eclipse Temurin](https://adoptium.net) Java runtime (GPL-2.0 with
the Classpath Exception). Each runs as a program of its own, under its own
licence, and is not part of Hylki.

© 2026 Hyprlab
