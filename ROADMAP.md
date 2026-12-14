# ROADMAP.md

> **Note:** This document preserves the original parity planning notes for **Native Furcadia**. For up-to-date documentation, see the [Native Furcadia Wiki](https://github.com/Aureustaur/native-furcadia/wiki) and the [Android Port Roadmap](https://github.com/Aureustaur/native-furcadia/wiki/Android-Port-Roadmap).

## Next milestone: several accounts in one client

Goal: play characters from more than one Furcadia account in one window, with one tab
per account.

### Design

- The login screen and the character picker show one tab per saved account. A tab shows
the part of the email before `@`; the full email is the hover text.
- The in-game view shows the account tabs above the character tabs, the way a browser
shows window tabs above page tabs.
- Selecting an account tab switches to a live character of that account. If no character
of that account is open, the client keeps the current character connected and opens that
account's character list.
- Each account keeps its own password, "Remember password", "Log in automatically" and
last character.

### Phase 1 - account store and tabs (implemented)

- [x] `SavedAccount` list in `config.ini`: `account.email=`, `account.password=`,
      `account.character=`, `account.remember_password=`, `account.auto_login=`, and
      `active_account=`.
- [x] Migration: a single `email=` / `password=` login becomes the first account.
- [x] Shared settings snapshots drop the whole account list, not only one password.
- [x] Account tabs on the login screen and the character picker, with `+ Account` and `x`.
- [x] `Authenticated` and `AuthError` replies carry the account email, so a late reply
      cannot land in the form of another account.
- [x] Each background session records its account (`BackgroundSession::account_idx`) and
      reloads that account's credentials when it becomes the active tab.
- [x] A character list for a background tab no longer sends the user back to the picker
      while a character is in game.

### Phase 2 - in-game account row (implemented and checked on a virtual display)

- [x] Account row above the character tabs, shown when two or more accounts are saved.
      "+ Account" keeps the live character and starts a blank account tab.
- [x] Label each character tab with the account name (the part of the email before `@`)
      when the open tabs belong to more than one account, in the game view and in the
      login and character-picker tab bars. With one account the labels stay plain.
- [ ] Reorder account tabs by drag, as character tabs already do.
- [ ] Show unread counts on the account tab.

### Phase 3 - isolation and polish

- [ ] Key `character_portraits`, `character_species` and
      `mention_nicknames_by_character` by account id as well as character shortname.
- [ ] Separate chat log folders when two accounts hold a character with the same name.
- [ ] Show the account in notification titles and whisper tab labels.
- [x] `+Char Window`: a save now holds a lock on `config.ini.lock`, reads the file, and
      merges the accounts another window wrote, so two windows no longer overwrite each
      other's saved login. The active account is stored by email, not by list position.
- [ ] Merge the other settings too: window size, colours and the last dream still follow
      the window that saved last.

### Phase 4 - testing before the release

- [ ] Unit tests: config migration, account roundtrip, shared snapshot. (Implemented.)
- [ ] Manual test matrix:
      two accounts with saved passwords;
      one account without a saved password;
      switch accounts with a character in game;
      reconnect on a background account after a dropped link;
      restart with auto-login on;
      forget an account that has live character tabs;
      upgrade from an old single-account `config.ini`;
      two windows (`+Char Window`) with a different account each, save in both, then
      restart and confirm both account tabs are there.
- [x] Checked that closing a character tab cannot blank the window: 12 scripted runs with
      a log on every path that can hide or unmap the window, 72 close clicks, no hide
      command and no black frame. Unmapping the X window from outside does produce a black
      window with a live process, and then the client paints nothing even when the window is
      mapped again, so only a restart brings the picture back. Cause unknown; not the tab
      code.
- [x] Check the in-game row and tab switching without a server: start the client with
      `FURC_DEMO_IN_GAME=1` to get three fake characters over two accounts. It opens no
      socket. Still needs a real login: connect, reconnect and the colour code resend.
- [ ] Confirm Furcadia's rules for simultaneous connections per account and per address.

### Storage rules after Phase 1

- "Remember my email address" is a choice for each account. It is on by default.
- With it off, the account is not written to `config.ini` at all. The email and the
  password stay in memory until the client closes, and the tab hover text says
  "not saved on this computer".
- A saved account always keeps its email, because the email names the tab. Only the
  password follows "Remember password".

## Overview
This document outlines the parity milestones for reimplementing the Furcadia client on Linux. The milestones are derived from the provided steps and user answers. Open questions and risks are also included.

## Milestones

### Networking/Login
- **Milestone:** Implement basic networking functionality to connect to the Furcadia server.
- **Description:** Develop the necessary code to establish a connection to the Furcadia server using the provided network protocol.
- **Dependencies:** None.
- **Open Questions:** Protocol reverse-engineering.
- **Risks:** Network protocol may require reverse-engineering to understand the communication format.

### Pounce/Character Monitoring
- **Milestone:** Implement character monitoring and pounce functionality.
- **Description:** Develop the code to monitor character movements and detect pounce events.
- **Dependencies:** Networking/Login.
- **Open Questions:** Specific implementation details of pounce feature.
- **Risks:** Pounce feature may require additional reverse-engineering.

### Chat Rendering
- **Milestone:** Implement chat rendering functionality.
- **Description:** Develop the code to render chat messages in the client interface.
- **Dependencies:** Networking/Login.
- **Open Questions:** Chat message formatting and display requirements.
- **Risks:** Chat message formatting may vary across different clients.

### Avatar/Map Display
- **Milestone:** Implement avatar and map display functionality.
- **Description:** Develop the code to render avatars and maps in the client interface.
- **Dependencies:** Networking/Login.
- **Open Questions:** Specific requirements for avatar and map display.
- **Risks:** Display requirements may vary across different clients.

### DragonSpeak Support
- **Milestone:** Implement DragonSpeak support.
- **Description:** Develop the code to handle DragonSpeak commands and scripts.
- **Dependencies:** Networking/Login.
- **Open Questions:** Specific DragonSpeak commands and script structure.
- **Risks:** DragonSpeak commands and scripts may require reverse-engineering.

### Dream Editor Compatibility
- **Milestone:** Implement compatibility with the Dream Editor.
- **Description:** Develop the code to allow the client to open and edit Dream Editor files.
- **Dependencies:** DragonSpeak Support.
- **Open Questions:** Specific requirements for Dream Editor compatibility.
- **Risks:** Dream Editor compatibility may require reverse-engineering.

### Sound (FMOD Replacement)
- **Milestone:** Implement sound functionality using an FMOD replacement.
- **Description:** Develop the code to handle sound playback using an FMOD replacement library.
- **Dependencies:** Networking/Login.
- **Open Questions:** Specific requirements for sound playback.
- **Risks:** Sound playback may require reverse-engineering.

### Packaging for Linux
- **Milestone:** Package the client for Linux.
- **Description:** Develop the code to package the client for Linux distribution.
- **Dependencies:** All previous milestones.
- **Open Questions:** Specific packaging requirements for Linux.
- **Risks:** Packaging may require additional configuration or setup.

## Open Questions
- What is the specific implementation details of the pounce feature?
- What are the specific requirements for chat message formatting and display?
- What are the specific requirements for avatar and map display?
- What are the specific DragonSpeak commands and script structure?
- What are the specific requirements for Dream Editor compatibility?
- What are the specific requirements for sound playback?

## Risks
- Protocol reverse-engineering may be required to understand the communication format.
- Pounce feature may require additional reverse-engineering.
- Chat message formatting may vary across different clients.
- Display requirements may vary across different clients.
- DragonSpeak commands and scripts may require reverse-engineering.
- Dream Editor compatibility may require reverse-engineering.
- Sound playback may require reverse-engineering.
