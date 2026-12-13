# Changelog

All notable changes to **Native Furcadia** will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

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
