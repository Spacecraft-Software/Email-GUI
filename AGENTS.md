# AGENTS.md: Email-GUI

Email-GUI is Spacecraft Software's desktop mail client, a hard fork of Hylki 2.4.0: Rust, GTK 4,
libadwaita, and Relm4. The code, binary, and app ID still use the `hylki` name until the rename
lands.

This is the only agent context file here (Steelbore Standard §5.7). Never add a `CLAUDE.md`.

## Build and test

- Build: `cargo build`. A release build needs a lot of memory; see [BUILDING](docs/BUILDING.md).
- Test: `cargo test`.
- Documentation check, after touching any `.md`: `python3 tools/check-docs.py`.
- After changing a user-facing string: `tools/update-pot.sh`.

GTK 4, libadwaita, WebKitGTK 6.0, and poppler-glib development files must be installed.

## Layout

- `src/worker.rs`: starts one mail thread per account and picks its backend by `Protocol`.
- `src/worker/{imap,pop3,jmap,graph,local}`: the backends. `local` is a Maildir tree and is the
  closest model for the planned pimdir backend.
- `src/config/accounts.rs`: the `Protocol` enum and account settings.
- `src/cache/`: the SQLCipher-encrypted cache. Never write decrypted mail outside it.
- `src/ui/`, `src/app/`: the interface. `src/mcp/`: the MCP server.

## Rules

- User-facing strings go through `i18n()`, or `i18n_c()` when the meaning needs context.
- Comments say why, not what.
- The license is AGPL-3.0-or-later and cannot be changed. Keep upstream notices.
- With pimdir, Neverest is the only writer of the store. This app reads it and queues changes.

## Upstream fixes: review three times a week

This repository is a hard fork of <https://github.com/hyprlab/hylki>. Upstream changes
are never merged wholesale, and nothing is sent upstream without the maintainer's
authorization (Steelbore Standard §6.4).

Review upstream three times a week, on Monday, Wednesday and Friday:

1. Fetch it: `git fetch --no-tags https://github.com/hyprlab/hylki main`.
2. List what is new since the last reviewed commit below:
   `git log --oneline <last-reviewed>..FETCH_HEAD`.
3. Pick security fixes, data-loss fixes, and mail-sync fixes. Leave features and
   refactors unless the maintainer asks for them.
4. On a branch, run `git cherry-pick -x <commit>` for each one, so the message names its
   source. The new commits must be signed (§6.3). Run the tests, then open a pull request
   in this repository.
5. In the same pull request, update the two lines below, even when nothing was picked.

- Last reviewed commit: `c143033e2c7f97fec4fbc14cc90352cc38545e12` (upstream 2026-12-31)
- Last review date: 2026-12-31 (fork point; next review due 2027-01-01)
