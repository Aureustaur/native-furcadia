# Changelog

All notable changes to **Native Furcadia** will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [3.4.8] - 2026-12-25

### Added

- Added a **Replace "You say" with your name** setting under **Settings → Whispers & Chat Behavior** (persisted in `config.ini` as `replace_you_say` and synced across devices, off by default). When enabled, your own Main Chat speech (`You say, "..."`) displays live as `<Character Name>: ...` with a clickable name link and preserves formatting, links, images, and your speech color, and saves in that format to chat logs.

## [3.4.7] - 2026-12-23

### Added

- Added a **Time format** setting (`12-hour (7:53 PM)` / `24-hour (19:53)`, defaulting to 12-hour) under **Settings → Whispers & Chat Behavior**, persisted in `config.ini` (`whisper_timestamps_24h`) and synced across devices. Toggling the format updates existing live whisper timestamps immediately.

### Fixed

- Live whisper-tab timestamps now use local system time (`local_now_ymd_hms()`) instead of UTC (`system_time_to_ymd_hms()`), matching the OS clock and saved whisper log files.

## [3.4.6] - 2026-12-23

### Added

- Highlight text in the chat input box, click **Link**, paste a URL, and press `Enter` or click **Insert** to wrap the selected text as a link.
- The `B`, `I`, and `U` toolbar buttons and `Ctrl+Shift+B`/`I`/`U` shortcuts now wrap highlighted text in place (or insert an empty tag pair with the cursor inside).

### Fixed

- Outgoing chat links now use Furcadia's native single-quoted `<a href='...'>label</a>` wire format (matching `Furcadia.exe`'s chat serializer), with automatic scheme normalization for bare domains, percent-encoding for spaces/quotes/non-ASCII characters, and rejection of unsafe URL schemes.
- Whisper tabs and detached whisper windows now preserve clickable links, formatting tags, and inline images instead of stripping them to plain text.
- Embedded newlines in chat/whisper input are collapsed to spaces before sending, and protocol encoding errors report a status message instead of disconnecting the session.
- `F8` / `Ctrl+R` now searches the active whisper tab before Main Chat, skips `name://` and `command://` spans, and normalizes URLs before opening.
- Guarded `Ctrl+U` with `!shift` and `Shift/Ctrl+ArrowLeft/Right` with `!wants_text` so keyboard formatting and text selection do not trigger game actions or turn the avatar.

## [3.4.5] - 2026-12-19

### Fixed

- Whispers with text like `whispers,`, ` to `, ` to you`, or quotes no longer open a wrong whisper tab named after the message text. Outgoing whisper echoes, incoming whispers, whisper tab lines, and whisper log files now share one parser that reads the server wrapper shape, so message text cannot change the peer name or cut the message body. Normal speech that mentions ` whispers,` stays in Main Chat.

## [3.4.4] - 2026-12-18

### Fixed

- Removing a furre from Pounce now stays gone after a restart. The Remove from Pounce buttons and menu entries now send `pounceremove <shortname>` to the server, as the official Furcadia web client does. Earlier versions sent `pounce remuser` or `pounce deluser`, which the server ignored, so the old Pounce list came back at login.

## [3.4.3] - 2026-12-15

### Added

- The Gift and Trade buttons now open menus with lists of common items. The Gift menu covers cookies, sweets, roses, gifts and other `give` items, plus direct `gift-*` items with an optional message. The Trade menu covers common trade items with the official item keywords, plus Start, Add Item, Remove Item, Accept, Reject and End controls. Both menus work from the looked-at player card and the right-click player menu.

### Fixed

- The Gift and Trade menus now send the correct Furcadia commands. Earlier versions used wrong item keywords for some items.
- Flatpak builds no longer fail with `Invalid cross-device link` when the build image has an older SDK than Flathub. The workflow copies the preinstalled runtime into the writable layer before the build.

## [3.4.2] - 2026-12-15

### Fixed

- Every tab and button in the top strip now has the same height. Before this, the active character tab used the bold font and hung lower than the account tabs.
- Logging in on another character no longer empties older Pounce entries. Entries from the earlier character's server list stay in the watch list as local watches and are checked again with normal online checks.

### Changed

- The Pounce watch list now belongs to one account. Clicking another account tab shows that account's own list, saved in `config.ini` as `account.watch=`. An older shared `watch=` list moves to the active account on load.

## [3.4.1] - 2026-12-14

### Fixed

- The top strip no longer fills with `New account` tabs. A blank account slot gets no tab unless it is the one you are filling in, and it is not written to `config.ini`, so the tabs stay gone after a restart. Before this, every `+ Account` click left an empty tab behind.
- The minimise, maximise and close buttons stay at the right edge of the top strip. Before this, the tab block took only the width of its tabs, so the buttons sat next to the tabs, near the left side.
- The account tabs use the font size and padding of the character tabs, so both rows line up.

### Added

- A CI check, `scripts/check_release_consistency.py`, fails when `packaging/flatpak/cargo-sources.json` no longer matches `Cargo.lock`, or when a release tag does not match the version in `Cargo.toml`. The release workflow runs it before it builds any package.

### Changed

- The rule that a slot needs an email to count as an account now lives in one place, `SavedAccount::has_email` and `SavedAccount::reaches_file`, so the tab strip, the saved list and the start-up index cannot drift apart.

## [3.4.0] - 2026-12-14

### Fixed

- The arrow keys walk whenever no text field has focus. Before this, the left and right arrows only walked while the chat box was empty, so a half-typed message stopped you walking north-west and south-east. The arrows and Home, Page Up, End and Page Down also walk with Alt held now.
- A character tab that does not fit the rest of its row now drops to the next row with its `x`, instead of running past the panel edge where the `x` was cut off and could not be clicked. A name too long for one row is shortened with `...`, and the account name is kept, so a narrow window still shows whose tab it is.
- A character tab that goes to the background keeps the account it was opened on. Before this, it took the name of the account you switched to, so the tab showed the wrong account.
- The small `x` that closes a character tab stays next to its tab. Before this, a narrow window could push the `x` to the next line, away from the tab it closes.
- The account tab you click is saved at once, even when that account has no saved password and no login starts. Before this, the tab you picked was forgotten at the next start unless a login had begun.
- Two client windows no longer overwrite each other's saved accounts. A save now locks `config.ini.lock`, reads the file, and keeps the accounts the other window wrote. The account to start with is stored by email instead of by list position. The lock file appears next to `config.ini` and can stay there.

- The Flatpak crate list (`cargo-sources.json`) is regenerated from `Cargo.lock`, so the offline Flatpak build resolves again after the dependency update.

### Added

- The window has no desktop title bar. The account tabs sit at the very top, like browser tabs, and the strip next to them drags the window; a double-click maximises it. The client draws its own minimise, maximise and close buttons on the right of that strip.
- The window edges resize it. A window without a desktop frame keeps no border, so the client adds thin resize strips of its own.
- A setting, "Use the desktop title bar", in the window behaviour section of Settings. It is off by default, which keeps the borderless top strip. Turn it on when a window without a frame cannot be moved or resized on your desktop, then restart the client. It is saved as `window_title_bar=true` in `config.ini`.
- Saved accounts: the client keeps a list of Furcadia accounts, each with its own email, password, "Remember password", "Log in automatically" and last character. The login screen and the character picker show one tab per account, with `+ Account` to add one and `x` to forget one.
- The in-game view shows the account tabs above the character tabs when two or more accounts are saved. Choosing an account with a live character switches to it; choosing one without keeps the current character connected and opens that account's character list.
- Character tabs show the account name (the part of the email before `@`) when the open tabs belong to more than one account, so the owner of each tab is clear. With one account the labels stay plain.
- A developer switch, `FURC_DEMO_IN_GAME=1`, opens the game view with three fake characters over two accounts. It opens no connection, so the in-game account row and tab switching can be checked without a Furcadia login.

### Changed

- Cargo dependencies were updated to their newest compatible versions with `cargo update`.
- `config.ini` stores accounts as `account.email=`, `account.password=`, `account.character=`, `account.remember_password=` and `account.auto_login=`, plus `active_account=`. An existing single-login `config.ini` upgrades to a one-account list on first start.
- "Remember my email address" is now a choice for each account, and it is on by default. With it off, that account is not written to `config.ini` at all, so its email and password stay in memory until the client closes. A saved account keeps its email because the email names its tab; only the password follows "Remember password".
- The account tabs moved out of the side panel and out of the top of the login and character screens into the window strip, so they look the same on every screen. In the game view, clicking the account that owns a live character still switches to that character.
- The character tabs moved out of the in-game side panel into the same window strip, next to the account tabs, with their `x` on each tab. The whole tab row now sits at the very top of the window, like browser tabs. The rows are packed from measured tab widths, so a tab and its `x` never leave the strip. When the window has room, the character tabs share the account line; when it does not, the tabs that do not fit move to the lines below.
- Shared settings snapshots now leave out the whole account list instead of one password.
- The tab rules are now small functions with tests: which tab an account click opens, where a tab lands when another one goes to the background, whether labels show the account name, and which account is saved for the next start. A wrong label or a lost tab now fails a test, without a live client.

## [3.3.0] - 2026-12-13

### Added

- Settings shows the client version at the top right of the header, and the heading wraps so the label stays visible in a narrow window or with a large font.
- Added `SECURITY.md` and `CHANGELOG.md` and aligned README layout with the Bear Built portfolio standard.

### Fixed

- Restored the per-character Main Chat mention nickname field in **Settings → Notifications**. Each character keeps its own list, and background character tabs alert on their own list.

### Changed

- Nickname edits are saved on focus loss, Settings close, hide to tray, or app exit instead of on every keystroke, so a cloud sync folder is not written twice per typed character. Opening Settings no longer adds empty nickname lines to `config.ini`.

## [3.2.1] - 2026-12-07

### Changed

- Updated repository URLs, AppStream/Flatpak metadata, packaging scripts, and GitHub update check endpoint for the migration to `Aureustaur/native-furcadia`.

## [3.2.0] - 2026-12-06

### Added

- Configurable notification popup surfaces (System popup, In-app banner, or Both), urgency, duration, and test popup button.
- Direct Linux desktop notification delivery over session D-Bus (`org.freedesktop.Notifications`).
- Optional 24-hour `HH:MM` timestamps on live whisper lines.

## [3.1.1] - 2026-12-05

### Added

- Added Settings > Ignores list management synced with chat commands, player menus, and whisper tabs.
