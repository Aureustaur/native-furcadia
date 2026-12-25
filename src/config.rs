//! Local user configuration persistence (`~/.config/furcadia-native/config.ini`)
//! and optional cloud-folder settings sync (`settings-<device-id>.ini`).
//!
//! Credentials (`email`, `password`, `remember_*`, `auto_login`) are stored only in
//! the local `config.ini` (created with `0o600` permissions on Unix) and are always
//! stripped before writing shared sync snapshots.

use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// Exclusive lock around one read, merge and write of `config.ini`.
///
/// A second client window holds the same lock, so the two windows cannot interleave a
/// read and a write and lose each other's accounts. The lock file is separate from
/// `config.ini`, so truncating the config never breaks the lock. The operating system
/// drops the lock when the process ends.
pub struct ConfigFileLock {
    file: fs::File,
}

impl ConfigFileLock {
    fn lock_path(path: &Path) -> PathBuf {
        let mut name = path.as_os_str().to_owned();
        name.push(".lock");
        PathBuf::from(name)
    }

    pub fn acquire(path: &Path) -> io::Result<Self> {
        let lock_path = Self::lock_path(path);
        if let Some(parent) = lock_path.parent() {
            fs::create_dir_all(parent)?;
        }
        let file = fs::OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .open(&lock_path)?;
        // Blocks until the other window finishes its own save.
        file.lock()?;
        Ok(Self { file })
    }
}

impl Drop for ConfigFileLock {
    fn drop(&mut self) {
        let _ = self.file.unlock();
    }
}

fn new_sync_device_id() -> String {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    format!("device-{stamp:x}-{:x}", std::process::id())
}

/// One saved Furcadia account.
///
/// The email names the account's tab, so an account is only written to disk when
/// [`Self::remember_email`] is on. An account with that choice off exists for this run
/// of the client only. Account credentials never leave the local `config.ini` and are
/// stripped from shared sync snapshots.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SavedAccount {
    pub email: String,
    pub password: String,
    /// When `false` this account is not written to `config.ini` at all, so neither its
    /// email nor its password is stored on disk.
    pub remember_email: bool,
    /// When `false` the password is not written to disk.
    pub remember_password: bool,
    /// Log in to this account at startup.
    pub auto_login: bool,
    /// Last character played on this account.
    pub character: String,
    /// Pounce watch list of this account.
    pub watchlist: Vec<String>,
}

impl Default for SavedAccount {
    fn default() -> Self {
        Self {
            email: String::new(),
            password: String::new(),
            remember_email: true,
            remember_password: true,
            auto_login: false,
            character: String::new(),
            watchlist: Vec::new(),
        }
    }
}

impl SavedAccount {
    /// True when the user typed an email here, so the entry is a real account and not the
    /// empty slot that "+ Account" opens.
    pub fn has_email(&self) -> bool {
        !self.email.trim().is_empty()
    }

    /// True when this account is written to `config.ini`.
    pub fn reaches_file(&self) -> bool {
        self.remember_email && self.has_email()
    }
}

/// Persisted login, logging, notification, font, tray, and Pounce preferences.
///
/// The top-level `email`, `password`, `character`, `remember_password` and `auto_login`
/// keys mirror the active entry of [`Self::accounts`]. They stay for older builds and
/// for the shared-settings snapshot; the account list is the source of truth.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClientConfig {
    pub accounts: Vec<SavedAccount>,
    /// Index into [`Self::accounts`] of the account the client starts with.
    pub active_account: usize,
    pub email: String,
    pub character: String,
    pub password: String,
    pub remember_email: bool,
    pub remember_password: bool,
    pub auto_login: bool,
    pub watchlist: Vec<String>,
    pub logging_enabled: bool,
    pub log_whispers: bool,
    /// When `true` (default), logs use Furcadia-style shared logs (one shared whispers/chat pool across all characters).
    /// When `false`, logs are isolated strictly per individual character.
    pub shared_logs_mode: bool,
    pub log_retention_days: u32,
    pub notify_enabled: bool,
    pub notify_whisper: bool,
    pub notify_pounce: bool,
    pub notify_mention: bool,
    pub notify_disconnect: bool,
    pub notify_only_unfocused: bool,
    /// Where alert popups appear: `System` (desktop notification), `InApp` (client banner), or `Both`.
    pub notify_popup_style: String,
    /// Desktop popup urgency hint: `Low`, `Normal`, or `Critical`.
    pub notify_urgency: String,
    /// Requested popup lifetime in seconds; `0` uses the desktop's default duration.
    pub notify_timeout_secs: u16,
    pub flash_taskbar_on_message: bool,
    pub flash_taskbar_on_main_chat: bool,
    pub blink_tray_on_alert: bool,
    pub mention_nicknames: String,
    /// Comma-separated mention nicknames keyed by normalized character shortname.
    pub mention_nicknames_by_character: std::collections::BTreeMap<String, String>,
    pub sound_enabled: bool,
    pub music_enabled: bool,
    pub minimize_to_tray: bool,
    pub close_to_tray: bool,
    pub font_family: String,
    pub font_size: u16,
    pub chat_font_size: u16,
    pub chat_text_color: u32,
    pub input_text_color: u32,
    pub my_speech_color: u32,
    pub bracket_text_color: u32,
    pub emote_text_color: u32,
    pub whisper_text_color: u32,
    pub emit_text_color: u32,
    pub shout_text_color: u32,
    pub roll_text_color: u32,
    pub success_text_color: u32,
    pub warning_text_color: u32,
    pub error_text_color: u32,
    pub tab_active_bg: u32,
    pub tab_active_text: u32,
    pub tab_unread_bg: u32,
    pub tab_unread_text: u32,
    pub tab_inactive_bg: u32,
    pub tab_inactive_text: u32,
    pub custom_ui_bg: bool,
    pub chat_bg_color: u32,
    pub panel_bg_color: u32,
    pub accent_color: u32,
    pub autocorrect: bool,
    pub anim_mode: String,
    pub theme: String,
    pub show_avatar_names: bool,
    pub pounce_visible: bool,
    pub pounce_detached: bool,
    pub pounce_show_offline: bool,
    pub show_debug_packets: bool,
    pub whisper_open_tab_on_incoming: bool,
    pub whisper_emote_in_whisper: bool,
    /// Show a local arrival timestamp on live whisper-tab lines.
    pub whisper_timestamps: bool,
    /// Format live whisper-tab timestamps as 24-hour (`HH:MM`) instead of 12-hour (`H:MM AM/PM`).
    pub whisper_timestamps_24h: bool,
    /// Replace `You say, "..."` in Main Chat with `<Character Name>: ...`.
    pub replace_you_say: bool,
    pub dream_bookmarks: Vec<String>,
    /// Locally ignored furre names. Furcadia keeps the ignore list in the client, so it is
    /// stored with the user's settings instead of on the server.
    pub ignore_list: Vec<String>,
    pub limit_view_range: bool,
    pub allow_dream_skins: bool,
    pub portrait_size: u16,
    pub check_updates_on_startup: bool,
    pub first_setup_done: bool,
    pub dice_roll: String,
    /// Local path to a folder managed by a cloud sync client; never copied into shared settings.
    pub sync_folder: String,
    /// Per-installation identifier used to keep log writes separate across devices.
    pub sync_device_id: String,
    /// Timestamp of this device's last synced preferences snapshot.
    pub sync_updated_at: u64,
    /// Last saved main window inner width in logical points (device-local).
    pub window_width: u16,
    /// Last saved main window inner height in logical points (device-local).
    pub window_height: u16,
    /// Whether the main window was maximized (device-local).
    pub window_maximized: bool,
    /// Whether the main window uses the desktop title bar and frame. Off by default: the
    /// client draws its own top strip, which holds the account tabs. This is the way back
    /// to a normal window on a desktop where a window without a frame cannot be moved or
    /// resized.
    pub window_title_bar: bool,
    /// Saved custom portrait `pp<id>` per normalized character shortname.
    pub character_portraits: std::collections::BTreeMap<String, u32>,
    /// Saved avatar species ID per normalized character shortname. `clogin.php` only returns
    /// color-only color codes, so the species is learned from the live server instead.
    pub character_species: std::collections::BTreeMap<String, u16>,
}

impl Default for ClientConfig {
    fn default() -> Self {
        Self {
            accounts: Vec::new(),
            active_account: 0,
            email: String::new(),
            character: String::new(),
            password: String::new(),
            remember_email: true,
            remember_password: true,
            auto_login: false,
            watchlist: Vec::new(),
            logging_enabled: true,
            log_whispers: true,
            shared_logs_mode: true,
            log_retention_days: 0,
            notify_enabled: true,
            notify_whisper: true,
            notify_pounce: true,
            notify_mention: true,
            notify_disconnect: true,
            notify_only_unfocused: true,
            notify_popup_style: "System".to_owned(),
            notify_urgency: "Normal".to_owned(),
            notify_timeout_secs: 0,
            flash_taskbar_on_message: true,
            flash_taskbar_on_main_chat: false,
            blink_tray_on_alert: true,
            mention_nicknames: String::new(),
            mention_nicknames_by_character: std::collections::BTreeMap::new(),
            sound_enabled: true,
            music_enabled: false,
            minimize_to_tray: false,
            close_to_tray: false,
            font_family: "Proportional".to_owned(),
            font_size: 13,
            chat_font_size: 13,
            chat_text_color: 0xf2f5fa,
            input_text_color: 0xffffff,
            my_speech_color: 0xfff8d7,
            bracket_text_color: 0x005c80,
            emote_text_color: 0xe8a0e4,
            whisper_text_color: 0xcd82eb,
            emit_text_color: 0x64d2e6,
            shout_text_color: 0x7daffa,
            roll_text_color: 0xc3e191,
            success_text_color: 0x64dc78,
            warning_text_color: 0xf0c35a,
            error_text_color: 0xf06464,
            tab_active_bg: 0x82c8ff,
            tab_active_text: 0x181006,
            tab_unread_bg: 0xfadc32,
            tab_unread_text: 0x140e06,
            tab_inactive_bg: 0x2a1e44,
            tab_inactive_text: 0xe6e0f0,
            custom_ui_bg: false,
            chat_bg_color: 0x170e2e,
            panel_bg_color: 0x221644,
            accent_color: 0xd4a94a,
            autocorrect: false,
            anim_mode: "Full".to_owned(),
            theme: "ClassicPurple".to_owned(),
            show_avatar_names: true,
            pounce_visible: true,
            pounce_detached: false,
            pounce_show_offline: true,
            show_debug_packets: false,
            whisper_open_tab_on_incoming: true,
            whisper_emote_in_whisper: true,
            whisper_timestamps: true,
            whisper_timestamps_24h: false,
            replace_you_say: false,
            dream_bookmarks: Vec::new(),
            ignore_list: Vec::new(),
            limit_view_range: true,
            allow_dream_skins: true,
            portrait_size: 64,
            check_updates_on_startup: true,
            first_setup_done: false,
            dice_roll: "1d6".to_owned(),
            sync_folder: String::new(),
            sync_device_id: String::new(),
            sync_updated_at: 0,
            window_width: 1200,
            window_height: 800,
            window_maximized: false,
            window_title_bar: false,
            character_portraits: std::collections::BTreeMap::new(),
            character_species: std::collections::BTreeMap::new(),
        }
    }
}

impl ClientConfig {
    /// Returns `~/.config/furcadia-native/config.ini` (or Windows `%APPDATA%\furcadia-native\config.ini`).
    pub fn default_path() -> Option<PathBuf> {
        let base = std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
            .or_else(|| std::env::var_os("APPDATA").map(PathBuf::from))
            .or_else(|| std::env::var_os("LOCALAPPDATA").map(PathBuf::from))
            .or_else(|| {
                std::env::var_os("USERPROFILE").map(|h| PathBuf::from(h).join("AppData/Roaming"))
            })?;
        Some(base.join("furcadia-native").join("config.ini"))
    }

    pub fn load_default() -> Self {
        let path = Self::default_path();
        let mut cfg = path
            .as_ref()
            .and_then(|p| Self::load(p).ok())
            .unwrap_or_default();
        if cfg.sync_device_id.is_empty() {
            cfg.sync_device_id = new_sync_device_id();
            if let Some(path) = path.as_ref() {
                let _ = cfg.save(path);
            }
        }
        if let Some(folder) = cfg.sync_folder_path() {
            let mut newest: Option<Self> = None;
            if let Ok(entries) = fs::read_dir(folder) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    if path.file_name().and_then(|n| n.to_str()).is_some_and(|n| {
                        n.starts_with("settings-") && n.ends_with(".ini")
                    }) {
                        if let Ok(shared) = Self::load(&path) {
                            if shared.sync_updated_at > 0
                                && newest
                                    .as_ref()
                                    .is_none_or(|old| shared.sync_updated_at >= old.sync_updated_at)
                            {
                                newest = Some(shared);
                            }
                        }
                    }
                }
            }
            if let Some(shared) = newest {
                cfg.apply_shared_settings(&shared);
            }
        }
        cfg
    }

    pub fn save_default(&self) -> io::Result<()> {
        let Some(path) = Self::default_path() else {
            return Ok(());
        };
        self.save(&path)?;
        self.save_shared_settings()
    }

    /// Saves to the default path and keeps the accounts another running client has
    /// written since this one loaded its copy.
    ///
    /// `dropped` holds the emails this client means to remove (forgotten accounts, and
    /// accounts whose "remember" choice is off). Those are deleted from the file instead
    /// of being copied back from it.
    pub fn save_default_merged(&self, dropped: &[String]) -> io::Result<()> {
        let Some(path) = Self::default_path() else {
            return Ok(());
        };
        self.save_merged(&path, dropped)
    }

    /// Saves to `path` under the config lock, keeping the accounts that are already in
    /// the file. Two running clients use this so neither loses the other's account.
    pub fn save_merged(&self, path: &Path, dropped: &[String]) -> io::Result<()> {
        // Best effort: the merge below already keeps the accounts, and a read-only or
        // network file system may refuse a lock.
        let _lock = ConfigFileLock::acquire(path).ok();
        let mut merged = self.clone();
        if let Ok(text) = fs::read_to_string(path) {
            let on_disk = Self::parse(&text);
            merged.merge_accounts_from(&on_disk, dropped);
        }
        merged.save(path)?;
        merged.save_shared_settings()
    }

    /// The account the client starts with.
    pub fn active_saved_account(&self) -> Option<&SavedAccount> {
        self.accounts.get(self.active_account)
    }

    /// Adds the accounts another client saved that this one does not have yet.
    ///
    /// The active account keeps this client's copy, because the user may have just typed
    /// a new password for it. Every other account takes the copy from the file, because
    /// this client cannot have edited it since it started.
    pub fn merge_accounts_from(&mut self, other: &Self, dropped: &[String]) {
        let is_dropped = |email: &str| {
            let email = email.trim();
            !email.is_empty()
                && dropped
                    .iter()
                    .any(|gone| gone.trim().eq_ignore_ascii_case(email))
        };
        // Remember which account is active by email, because dropping an account can
        // move its position in the list.
        let active_email = self
            .active_saved_account()
            .map(|account| account.email.trim().to_ascii_lowercase())
            .unwrap_or_default();
        self.accounts
            .retain(|account| !is_dropped(&account.email));
        for account in &other.accounts {
            if !account.remember_email || is_dropped(&account.email) {
                continue;
            }
            let email_key = account.email.trim().to_ascii_lowercase();
            if email_key.is_empty() || email_key == active_email {
                continue;
            }
            if let Some(mine) = self
                .accounts
                .iter_mut()
                .find(|mine| mine.email.trim().eq_ignore_ascii_case(&account.email))
            {
                *mine = account.clone();
            } else {
                self.accounts.push(account.clone());
            }
        }
        if !active_email.is_empty() {
            if let Some(idx) = self.account_index_for_email(&active_email) {
                self.active_account = idx;
            }
        }
    }

    pub fn save_local_default(&self) -> io::Result<()> {
        let Some(path) = Self::default_path() else {
            return Ok(());
        };
        self.save(&path)
    }

    pub fn shared_settings_path(&self) -> Option<PathBuf> {
        let folder = self.sync_folder_path()?;
        let id: String = self
            .sync_device_id
            .chars()
            .filter(|c| c.is_ascii_alphanumeric() || *c == '-')
            .collect();
        (!id.is_empty()).then(|| folder.join(format!("settings-{id}.ini")))
    }

    pub fn sync_folder_path(&self) -> Option<PathBuf> {
        let folder = self.sync_folder.trim();
        (!folder.is_empty()).then(|| PathBuf::from(folder))
    }

    pub fn has_shared_settings(&self) -> bool {
        self.sync_folder_path().is_some_and(|folder| {
            fs::read_dir(folder)
                .ok()
                .into_iter()
                .flatten()
                .flatten()
                .any(|entry| {
                    let path = entry.path();
                    let is_snapshot = entry
                        .file_name()
                        .to_string_lossy()
                        .starts_with("settings-")
                        && path
                            .extension()
                            .and_then(|ext| ext.to_str())
                            .is_some_and(|ext| ext.eq_ignore_ascii_case("ini"));
                    is_snapshot
                        && Self::load(&path)
                            .is_ok_and(|snapshot| snapshot.sync_updated_at > 0)
                })
        })
    }

    fn save_shared_settings(&self) -> io::Result<()> {
        let Some(path) = self.shared_settings_path() else {
            return Ok(());
        };
        let mut shared = self.clone();
        shared.email.clear();
        shared.password.clear();
        shared.accounts.clear();
        shared.active_account = 0;
        shared.remember_email = false;
        shared.remember_password = false;
        shared.auto_login = false;
        shared.sync_folder.clear();
        shared.sync_device_id.clear();
        shared.sync_updated_at = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis()
            .min(u128::from(u64::MAX)) as u64;
        shared.save(&path)
    }

    fn apply_shared_settings(&mut self, shared: &Self) {
        self.character = shared.character.clone();
        self.watchlist = shared.watchlist.clone();
        if let Some(account) = self.accounts.get_mut(self.active_account) {
            account.watchlist = shared.watchlist.clone();
        }
        self.logging_enabled = shared.logging_enabled;
        self.log_whispers = shared.log_whispers;
        self.shared_logs_mode = shared.shared_logs_mode;
        self.log_retention_days = shared.log_retention_days;
        self.notify_enabled = shared.notify_enabled;
        self.notify_whisper = shared.notify_whisper;
        self.notify_pounce = shared.notify_pounce;
        self.notify_mention = shared.notify_mention;
        self.notify_disconnect = shared.notify_disconnect;
        self.notify_only_unfocused = shared.notify_only_unfocused;
        self.notify_popup_style = shared.notify_popup_style.clone();
        self.notify_urgency = shared.notify_urgency.clone();
        self.notify_timeout_secs = shared.notify_timeout_secs;
        self.flash_taskbar_on_message = shared.flash_taskbar_on_message;
        self.flash_taskbar_on_main_chat = shared.flash_taskbar_on_main_chat;
        self.blink_tray_on_alert = shared.blink_tray_on_alert;
        self.mention_nicknames = shared.mention_nicknames.clone();
        for (character, nicknames) in &shared.mention_nicknames_by_character {
            self.mention_nicknames_by_character
                .insert(character.clone(), nicknames.clone());
        }
        self.sound_enabled = shared.sound_enabled;
        self.music_enabled = shared.music_enabled;
        self.minimize_to_tray = shared.minimize_to_tray;
        self.close_to_tray = shared.close_to_tray;
        self.font_family = shared.font_family.clone();
        self.font_size = shared.font_size;
        self.chat_font_size = shared.chat_font_size;
        self.chat_text_color = shared.chat_text_color;
        self.input_text_color = shared.input_text_color;
        self.my_speech_color = shared.my_speech_color;
        self.bracket_text_color = shared.bracket_text_color;
        self.emote_text_color = shared.emote_text_color;
        self.whisper_text_color = shared.whisper_text_color;
        self.emit_text_color = shared.emit_text_color;
        self.shout_text_color = shared.shout_text_color;
        self.roll_text_color = shared.roll_text_color;
        self.success_text_color = shared.success_text_color;
        self.warning_text_color = shared.warning_text_color;
        self.error_text_color = shared.error_text_color;
        self.tab_active_bg = shared.tab_active_bg;
        self.tab_active_text = shared.tab_active_text;
        self.tab_unread_bg = shared.tab_unread_bg;
        self.tab_unread_text = shared.tab_unread_text;
        self.tab_inactive_bg = shared.tab_inactive_bg;
        self.tab_inactive_text = shared.tab_inactive_text;
        self.custom_ui_bg = shared.custom_ui_bg;
        self.chat_bg_color = shared.chat_bg_color;
        self.panel_bg_color = shared.panel_bg_color;
        self.accent_color = shared.accent_color;
        self.autocorrect = shared.autocorrect;
        self.anim_mode = shared.anim_mode.clone();
        self.theme = shared.theme.clone();
        self.show_avatar_names = shared.show_avatar_names;
        self.pounce_visible = shared.pounce_visible;
        self.pounce_detached = shared.pounce_detached;
        self.pounce_show_offline = shared.pounce_show_offline;
        self.show_debug_packets = shared.show_debug_packets;
        self.whisper_open_tab_on_incoming = shared.whisper_open_tab_on_incoming;
        self.whisper_emote_in_whisper = shared.whisper_emote_in_whisper;
        self.whisper_timestamps = shared.whisper_timestamps;
        self.whisper_timestamps_24h = shared.whisper_timestamps_24h;
        self.replace_you_say = shared.replace_you_say;
        self.dream_bookmarks = shared.dream_bookmarks.clone();
        self.ignore_list = shared.ignore_list.clone();
        self.limit_view_range = shared.limit_view_range;
        self.allow_dream_skins = shared.allow_dream_skins;
        self.portrait_size = shared.portrait_size;
        self.check_updates_on_startup = shared.check_updates_on_startup;
        self.first_setup_done = shared.first_setup_done;
        self.dice_roll = shared.dice_roll.clone();
        for (k, &v) in &shared.character_portraits {
            if !k.is_empty() && v > 0 {
                self.character_portraits.insert(k.clone(), v);
            }
        }
        for (k, &v) in &shared.character_species {
            if !k.is_empty() && v > 0 {
                self.character_species.insert(k.clone(), v);
            }
        }
    }

    pub fn load(path: &Path) -> io::Result<Self> {
        let text = fs::read_to_string(path)?;
        Ok(Self::parse(&text))
    }

    /// Writes configuration to `path`. On Unix, the file is created with `0o600`
    /// permissions atomically to avoid a world-readable window for saved credentials.
    pub fn save(&self, path: &Path) -> io::Result<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let data = self.serialize();
        #[cfg(unix)]
        {
            use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
            let mut file = fs::OpenOptions::new()
                .write(true)
                .create(true)
                .truncate(true)
                .mode(0o600)
                .open(path)?;
            file.write_all(data.as_bytes())?;
            let _ = fs::set_permissions(path, fs::Permissions::from_mode(0o600));
        }
        #[cfg(not(unix))]
        {
            fs::write(path, data)?;
        }
        Ok(())
    }

    fn parse_hex_rgb(raw: &str, fallback: u32) -> u32 {
        u32::from_str_radix(raw.trim().trim_start_matches('#'), 16)
            .map(|v| v & 0xffffff)
            .unwrap_or(fallback)
    }

    pub fn parse(text: &str) -> Self {
        let mut cfg = Self::default();
        // The email names the account to start with. A position in the list is not stable
        // when another window adds or drops an account.
        let mut active_email_hint: Option<String> = None;
        for line in text.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }
            if let Some((k, v)) = line.split_once('=') {
                match k.trim() {
                    "email" => cfg.email = v.trim().to_owned(),
                    "character" => cfg.character = v.trim().to_owned(),
                    // Preserve leading/trailing spaces in passwords; only strip trailing CR.
                    "password" => cfg.password = v.trim_end_matches('\r').to_owned(),
                    "remember_email" => cfg.remember_email = v.trim() != "false",
                    "remember_password" => cfg.remember_password = v.trim() != "false",
                    "remember_login" => {
                        let flag = v.trim() != "false";
                        cfg.remember_email = flag;
                        cfg.remember_password = flag;
                    }
                    "auto_login" => cfg.auto_login = v.trim() == "true",
                    "active_account" => cfg.active_account = v.trim().parse().unwrap_or(0),
                    "active_account_email" => active_email_hint = Some(v.trim().to_owned()),
                    "account.email" => cfg.accounts.push(SavedAccount {
                        email: v.trim().to_owned(),
                        ..SavedAccount::default()
                    }),
                    "account.password" => {
                        if let Some(account) = cfg.accounts.last_mut() {
                            account.password = v.trim_end_matches('\r').to_owned();
                        }
                    }
                    "account.character" => {
                        if let Some(account) = cfg.accounts.last_mut() {
                            account.character = v.trim().to_owned();
                        }
                    }
                    "account.remember_email" => {
                        if let Some(account) = cfg.accounts.last_mut() {
                            account.remember_email = v.trim() != "false";
                        }
                    }
                    "account.remember_password" => {
                        if let Some(account) = cfg.accounts.last_mut() {
                            account.remember_password = v.trim() != "false";
                        }
                    }
                    "account.auto_login" => {
                        if let Some(account) = cfg.accounts.last_mut() {
                            account.auto_login = v.trim() == "true";
                        }
                    }
                    "watch" => {
                        cfg.watchlist = v
                            .split(',')
                            .map(str::trim)
                            .filter(|s| !s.is_empty())
                            .map(ToOwned::to_owned)
                            .collect();
                    }
                    "account.watch" => {
                        if let Some(account) = cfg.accounts.last_mut() {
                            account.watchlist = v
                                .split(',')
                                .map(str::trim)
                                .filter(|s| !s.is_empty())
                                .map(ToOwned::to_owned)
                                .collect();
                        }
                    }
                    "logging_enabled" => cfg.logging_enabled = v.trim() != "false",
                    "log_whispers" => cfg.log_whispers = v.trim() != "false",
                    "shared_logs_mode" => cfg.shared_logs_mode = v.trim() != "false",
                    "log_retention_days" => {
                        if let Ok(days) = v.trim().parse::<u32>() {
                            cfg.log_retention_days = days;
                        }
                    }
                    "notify_enabled" => cfg.notify_enabled = v.trim() != "false",
                    "notify_whisper" => cfg.notify_whisper = v.trim() != "false",
                    "notify_pounce" => cfg.notify_pounce = v.trim() != "false",
                    "notify_mention" => cfg.notify_mention = v.trim() != "false",
                    "notify_disconnect" => cfg.notify_disconnect = v.trim() != "false",
                    "notify_only_unfocused" => cfg.notify_only_unfocused = v.trim() != "false",
                    "notify_popup_style" => {
                        cfg.notify_popup_style = match v.trim().to_ascii_lowercase().as_str() {
                            "inapp" | "in-app" | "in_app" => "InApp".to_owned(),
                            "both" => "Both".to_owned(),
                            _ => "System".to_owned(),
                        };
                    }
                    "notify_urgency" => {
                        cfg.notify_urgency =
                            crate::notify::NotifyUrgency::parse(v).as_str().to_owned();
                    }
                    "notify_timeout_secs" => {
                        if let Ok(secs) = v.trim().parse::<u16>() {
                            cfg.notify_timeout_secs = secs.min(120);
                        }
                    }
                    "flash_taskbar_on_message" => cfg.flash_taskbar_on_message = v.trim() != "false",
                    "flash_taskbar_on_main_chat" => cfg.flash_taskbar_on_main_chat = v.trim() == "true",
                    "blink_tray_on_alert" => cfg.blink_tray_on_alert = v.trim() != "false",
                    "mention_nicknames" => cfg.mention_nicknames = v.trim().to_owned(),
                    "mention_nickname_character" => {
                        if let Some((name, nicknames)) = v.split_once('|') {
                            let key: String = name
                                .chars()
                                .filter(|c| c.is_ascii_alphanumeric())
                                .map(|c| c.to_ascii_lowercase())
                                .collect();
                            if !key.is_empty() {
                                cfg.mention_nicknames_by_character.insert(
                                    key,
                                    nicknames.trim().replace(['\r', '\n'], ","),
                                );
                            }
                        }
                    }
                    "sound_enabled" => cfg.sound_enabled = v.trim() != "false",
                    "music_enabled" => cfg.music_enabled = v.trim() == "true",
                    "minimize_to_tray" => cfg.minimize_to_tray = v.trim() == "true",
                    "close_to_tray" => cfg.close_to_tray = v.trim() == "true",
                    "font_family" => {
                        let f = v.trim();
                        if !f.is_empty() {
                            cfg.font_family = f.to_owned();
                        }
                    }
                    "font_size" => {
                        if let Ok(sz) = v.trim().parse::<u16>() {
                            cfg.font_size = sz.clamp(9, 28);
                        }
                    }
                    "chat_font_size" => {
                        if let Ok(sz) = v.trim().parse::<u16>() {
                            cfg.chat_font_size = sz.clamp(9, 28);
                        }
                    }
                    "chat_text_color" => {
                        cfg.chat_text_color = Self::parse_hex_rgb(v, cfg.chat_text_color);
                    }
                    "input_text_color" => {
                        cfg.input_text_color = Self::parse_hex_rgb(v, cfg.input_text_color);
                    }
                    "my_speech_color" => {
                        cfg.my_speech_color = Self::parse_hex_rgb(v, cfg.my_speech_color);
                    }
                    "bracket_text_color" => {
                        cfg.bracket_text_color = Self::parse_hex_rgb(v, cfg.bracket_text_color);
                    }
                    "emote_text_color" => {
                        cfg.emote_text_color = Self::parse_hex_rgb(v, cfg.emote_text_color);
                    }
                    "whisper_text_color" => {
                        cfg.whisper_text_color = Self::parse_hex_rgb(v, cfg.whisper_text_color);
                    }
                    "emit_text_color" => {
                        cfg.emit_text_color = Self::parse_hex_rgb(v, cfg.emit_text_color);
                    }
                    "shout_text_color" => {
                        cfg.shout_text_color = Self::parse_hex_rgb(v, cfg.shout_text_color);
                    }
                    "roll_text_color" => {
                        cfg.roll_text_color = Self::parse_hex_rgb(v, cfg.roll_text_color);
                    }
                    "success_text_color" => {
                        cfg.success_text_color = Self::parse_hex_rgb(v, cfg.success_text_color);
                    }
                    "warning_text_color" => {
                        cfg.warning_text_color = Self::parse_hex_rgb(v, cfg.warning_text_color);
                    }
                    "error_text_color" => {
                        cfg.error_text_color = Self::parse_hex_rgb(v, cfg.error_text_color);
                    }
                    "tab_active_bg" => {
                        cfg.tab_active_bg = Self::parse_hex_rgb(v, cfg.tab_active_bg);
                    }
                    "tab_active_text" => {
                        cfg.tab_active_text = Self::parse_hex_rgb(v, cfg.tab_active_text);
                    }
                    "tab_unread_bg" => {
                        cfg.tab_unread_bg = Self::parse_hex_rgb(v, cfg.tab_unread_bg);
                    }
                    "tab_unread_text" => {
                        cfg.tab_unread_text = Self::parse_hex_rgb(v, cfg.tab_unread_text);
                    }
                    "tab_inactive_bg" => {
                        cfg.tab_inactive_bg = Self::parse_hex_rgb(v, cfg.tab_inactive_bg);
                    }
                    "tab_inactive_text" => {
                        cfg.tab_inactive_text = Self::parse_hex_rgb(v, cfg.tab_inactive_text);
                    }
                    "custom_ui_bg" => cfg.custom_ui_bg = v.trim() == "true",
                    "chat_bg_color" => {
                        cfg.chat_bg_color = Self::parse_hex_rgb(v, cfg.chat_bg_color);
                    }
                    "panel_bg_color" => {
                        cfg.panel_bg_color = Self::parse_hex_rgb(v, cfg.panel_bg_color);
                    }
                    "accent_color" => {
                        cfg.accent_color = Self::parse_hex_rgb(v, cfg.accent_color);
                    }
                    "autocorrect" => cfg.autocorrect = v.trim() == "true",
                    "anim_mode" => {
                        let m = v.trim();
                        if matches!(m, "Full" | "Half" | "Off") {
                            cfg.anim_mode = m.to_owned();
                        }
                    }
                    "theme" => {
                        let t = v.trim();
                        if !t.is_empty() {
                            cfg.theme = t.to_owned();
                        }
                    }
                    "show_avatar_names" => cfg.show_avatar_names = v.trim() != "false",
                    "pounce_visible" => cfg.pounce_visible = v.trim() != "false",
                    "pounce_detached" => cfg.pounce_detached = v.trim() == "true",
                    "pounce_show_offline" => cfg.pounce_show_offline = v.trim() != "false",
                    "show_debug_packets" => cfg.show_debug_packets = v.trim() == "true",
                    "whisper_open_tab_on_incoming" => {
                        cfg.whisper_open_tab_on_incoming = v.trim() != "false"
                    }
                    "whisper_emote_in_whisper" => {
                        cfg.whisper_emote_in_whisper = v.trim() != "false"
                    }
                    "whisper_timestamps" => cfg.whisper_timestamps = v.trim() != "false",
                    "whisper_timestamps_24h" => {
                        cfg.whisper_timestamps_24h = v.trim() == "true"
                    }
                    "replace_you_say" => cfg.replace_you_say = v.trim() == "true",
                    "dreams" => {
                        cfg.dream_bookmarks = v
                            .split(',')
                            .map(str::trim)
                            .filter(|s| !s.is_empty())
                            .map(ToOwned::to_owned)
                            .collect();
                    }
                    "ignores" => {
                        cfg.ignore_list = v
                            .split(',')
                            .map(str::trim)
                            .filter(|s| !s.is_empty())
                            .map(ToOwned::to_owned)
                            .collect();
                    }
                    "limit_view_range" => cfg.limit_view_range = v.trim() != "false",
                    "allow_dream_skins" => cfg.allow_dream_skins = v.trim() != "false",
                    "portrait_size" => {
                        if let Ok(sz) = v.trim().parse::<u16>() {
                            cfg.portrait_size = sz.clamp(48, 160);
                        }
                    }
                    "check_updates_on_startup" => {
                        cfg.check_updates_on_startup = v.trim() != "false"
                    }
                    "first_setup_done" => cfg.first_setup_done = v.trim() == "true",
                    "dice_roll" => {
                        let d = v.trim();
                        if !d.is_empty() {
                            cfg.dice_roll = d.to_owned();
                        }
                    }
                    "sync_folder" => cfg.sync_folder = v.trim().to_owned(),
                    "sync_device_id" => cfg.sync_device_id = v.trim().to_owned(),
                    "sync_updated_at" => cfg.sync_updated_at = v.trim().parse().unwrap_or(0),
                    "window_width" => {
                        if let Ok(w) = v.trim().parse::<u16>() {
                            cfg.window_width = w.clamp(640, 7680);
                        }
                    }
                    "window_height" => {
                        if let Ok(h) = v.trim().parse::<u16>() {
                            cfg.window_height = h.clamp(420, 4320);
                        }
                    }
                    "window_maximized" => cfg.window_maximized = v.trim() == "true",
                    "window_title_bar" => cfg.window_title_bar = v.trim() == "true",
                    "character_portraits" => {
                        cfg.character_portraits = v
                            .split(',')
                            .filter_map(|entry| {
                                let (name, id_str) = entry.trim().split_once(':')?;
                                let key: String = name
                                    .chars()
                                    .filter(|c| c.is_ascii_alphanumeric())
                                    .map(|c| c.to_ascii_lowercase())
                                    .collect();
                                let pid = id_str.trim().parse::<u32>().ok()?;
                                (!key.is_empty() && pid > 0).then_some((key, pid))
                            })
                            .collect();
                    }
                    "character_species" => {
                        cfg.character_species = v
                            .split(',')
                            .filter_map(|entry| {
                                let (name, id_str) = entry.trim().split_once(':')?;
                                let key: String = name
                                    .chars()
                                    .filter(|c| c.is_ascii_alphanumeric())
                                    .map(|c| c.to_ascii_lowercase())
                                    .collect();
                                let species = id_str.trim().parse::<u16>().ok()?;
                                (!key.is_empty() && species > 0).then_some((key, species))
                            })
                            .collect();
                    }
                    _ => {}
                }
            }
        }
        // Migrate the pre-multi-account single login into the account list, so an
        // existing `config.ini` opens with its account already in the first tab.
        if cfg.accounts.is_empty() && (!cfg.email.is_empty() || !cfg.character.is_empty()) {
            cfg.accounts.push(SavedAccount {
                email: cfg.email.clone(),
                password: cfg.password.clone(),
                remember_email: cfg.remember_email,
                remember_password: cfg.remember_password,
                auto_login: cfg.auto_login,
                character: cfg.character.clone(),
                watchlist: Vec::new(),
            });
        }
        if cfg.accounts.is_empty() {
            // A client with "Remember my email address" off saves no account at all, so
            // the placeholder must keep that choice instead of defaulting it back on.
            cfg.accounts.push(SavedAccount {
                remember_email: cfg.remember_email,
                ..SavedAccount::default()
            });
        }
        cfg.active_account = cfg.active_account.min(cfg.accounts.len() - 1);
        if let Some(email) = active_email_hint.as_deref() {
            if let Some(idx) = cfg.account_index_for_email(email) {
                cfg.active_account = idx;
            }
        }
        // Older builds stored one watch list for all accounts. It belongs to the
        // account that was active when the file was written.
        let legacy_watch = std::mem::take(&mut cfg.watchlist);
        if let Some(account) = cfg.accounts.get_mut(cfg.active_account) {
            if account.watchlist.is_empty() {
                account.watchlist = legacy_watch;
            }
        }
        cfg.sync_legacy_login_from_active_account();
        let character_key: String = cfg
            .character
            .chars()
            .filter(|c| c.is_ascii_alphanumeric())
            .map(|c| c.to_ascii_lowercase())
            .collect();
        if cfg.mention_nicknames_by_character.is_empty() && !character_key.is_empty() {
            // Migrate the former single-list setting to the character it belonged to.
            cfg.mention_nicknames_by_character
                .insert(character_key.clone(), cfg.mention_nicknames.clone());
        }
        if let Some(nicknames) = cfg.mention_nicknames_by_character.get(&character_key) {
            cfg.mention_nicknames = nicknames.clone();
        } else if !cfg.mention_nicknames_by_character.is_empty() {
            cfg.mention_nicknames.clear();
        }
        cfg
    }

    pub fn serialize(&self) -> String {
        let strip_nl = |s: &str| s.replace(['\r', '\n'], "");
        let saved_email = if self.remember_email {
            strip_nl(&self.email)
        } else {
            String::new()
        };
        let saved_pass = if self.remember_password {
            strip_nl(&self.password)
        } else {
            String::new()
        };
        let safe_character = strip_nl(&self.character);
        let safe_sync_folder = strip_nl(&self.sync_folder);
        let portraits_str: String = self
            .character_portraits
            .iter()
            .filter(|(k, &v)| !k.is_empty() && v > 0)
            .map(|(k, v)| format!("{k}:{v}"))
            .collect::<Vec<_>>()
            .join(",");
        let species_str: String = self
            .character_species
            .iter()
            .filter(|(k, &v)| !k.is_empty() && v > 0)
            .map(|(k, v)| format!("{k}:{v}"))
            .collect::<Vec<_>>()
            .join(",");
        let mut serialized = format!(
            "remember_email={}\nremember_password={}\nauto_login={}\nemail={}\ncharacter={}\npassword={}\nwatch={}\nlogging_enabled={}\nlog_whispers={}\nshared_logs_mode={}\nlog_retention_days={}\nnotify_enabled={}\nnotify_whisper={}\nnotify_pounce={}\nnotify_mention={}\nnotify_disconnect={}\nnotify_only_unfocused={}\nnotify_popup_style={}\nnotify_urgency={}\nnotify_timeout_secs={}\nflash_taskbar_on_message={}\nflash_taskbar_on_main_chat={}\nblink_tray_on_alert={}\nmention_nicknames={}\nsound_enabled={}\nmusic_enabled={}\nminimize_to_tray={}\nclose_to_tray={}\nfont_family={}\nfont_size={}\nchat_font_size={}\nchat_text_color={:06x}\ninput_text_color={:06x}\nmy_speech_color={:06x}\nbracket_text_color={:06x}\nemote_text_color={:06x}\nwhisper_text_color={:06x}\nemit_text_color={:06x}\nshout_text_color={:06x}\nroll_text_color={:06x}\nsuccess_text_color={:06x}\nwarning_text_color={:06x}\nerror_text_color={:06x}\ntab_active_bg={:06x}\ntab_active_text={:06x}\ntab_unread_bg={:06x}\ntab_unread_text={:06x}\ntab_inactive_bg={:06x}\ntab_inactive_text={:06x}\ncustom_ui_bg={}\nchat_bg_color={:06x}\npanel_bg_color={:06x}\naccent_color={:06x}\nautocorrect={}\nanim_mode={}\ntheme={}\nshow_avatar_names={}\npounce_visible={}\npounce_detached={}\npounce_show_offline={}\nshow_debug_packets={}\nwhisper_open_tab_on_incoming={}\nwhisper_emote_in_whisper={}\nwhisper_timestamps={}\nwhisper_timestamps_24h={}\nreplace_you_say={}\ndreams={}\nignores={}\nlimit_view_range={}\nallow_dream_skins={}\nportrait_size={}\ncheck_updates_on_startup={}\nfirst_setup_done={}\ndice_roll={}\nsync_folder={}\nsync_device_id={}\nsync_updated_at={}\nwindow_width={}\nwindow_height={}\nwindow_maximized={}\nwindow_title_bar={}\ncharacter_portraits={}\ncharacter_species={}\n",
            self.remember_email,
            self.remember_password,
            self.auto_login,
            saved_email,
            safe_character,
            saved_pass,
            self.watchlist.join(","),
            self.logging_enabled,
            self.log_whispers,
            self.shared_logs_mode,
            self.log_retention_days,
            self.notify_enabled,
            self.notify_whisper,
            self.notify_pounce,
            self.notify_mention,
            self.notify_disconnect,
            self.notify_only_unfocused,
            self.notify_popup_style,
            self.notify_urgency,
            self.notify_timeout_secs,
            self.flash_taskbar_on_message,
            self.flash_taskbar_on_main_chat,
            self.blink_tray_on_alert,
            self.mention_nicknames.replace(['\r', '\n'], ","),
            self.sound_enabled,
            self.music_enabled,
            self.minimize_to_tray,
            self.close_to_tray,
            self.font_family,
            self.font_size,
            self.chat_font_size,
            self.chat_text_color,
            self.input_text_color,
            self.my_speech_color,
            self.bracket_text_color,
            self.emote_text_color,
            self.whisper_text_color,
            self.emit_text_color,
            self.shout_text_color,
            self.roll_text_color,
            self.success_text_color,
            self.warning_text_color,
            self.error_text_color,
            self.tab_active_bg,
            self.tab_active_text,
            self.tab_unread_bg,
            self.tab_unread_text,
            self.tab_inactive_bg,
            self.tab_inactive_text,
            self.custom_ui_bg,
            self.chat_bg_color,
            self.panel_bg_color,
            self.accent_color,
            self.autocorrect,
            self.anim_mode,
            self.theme,
            self.show_avatar_names,
            self.pounce_visible,
            self.pounce_detached,
            self.pounce_show_offline,
            self.show_debug_packets,
            self.whisper_open_tab_on_incoming,
            self.whisper_emote_in_whisper,
            self.whisper_timestamps,
            self.whisper_timestamps_24h,
            self.replace_you_say,
            self.dream_bookmarks.join(","),
            self.ignore_list.join(","),
            self.limit_view_range,
            self.allow_dream_skins,
            self.portrait_size,
            self.check_updates_on_startup,
            self.first_setup_done,
            self.dice_roll,
            safe_sync_folder,
            self.sync_device_id,
            self.sync_updated_at,
            self.window_width,
            self.window_height,
            self.window_maximized,
            self.window_title_bar,
            portraits_str,
            species_str
        );
        for (character, nicknames) in &self.mention_nicknames_by_character {
            let key: String = character
                .chars()
                .filter(|c| c.is_ascii_alphanumeric())
                .map(|c| c.to_ascii_lowercase())
                .collect();
            if !key.is_empty() {
                serialized.push_str(&format!(
                    "mention_nickname_character={key}|{}\n",
                    nicknames.replace(['\r', '\n'], ",")
                ));
            }
        }
        serialized.push_str(&format!("active_account={}\n", self.active_account));
        // An account the user chose not to remember must not leak its email through this
        // hint either.
        let active_email = self
            .active_saved_account()
            .filter(|account| account.remember_email)
            .map(|account| strip_nl(&account.email))
            .unwrap_or_default();
        serialized.push_str(&format!("active_account_email={active_email}\n"));
        // An account the user chose not to remember is skipped whole, so its email and
        // its password both stay out of the file.
        for account in self
            .accounts
            .iter()
            .filter(|account| account.remember_email)
        {
            let password = if account.remember_password {
                strip_nl(&account.password)
            } else {
                String::new()
            };
            serialized.push_str(&format!(
                "account.email={}\naccount.password={}\naccount.character={}\naccount.remember_email={}\naccount.remember_password={}\naccount.auto_login={}\naccount.watch={}\n",
                strip_nl(&account.email),
                password,
                strip_nl(&account.character),
                account.remember_email,
                account.remember_password,
                account.auto_login,
                strip_nl(&account.watchlist.join(",")),
            ));
        }
        serialized
    }

    /// Copies the active account's credentials into the legacy top-level keys.
    pub fn sync_legacy_login_from_active_account(&mut self) {
        let Some(account) = self.accounts.get(self.active_account).cloned() else {
            return;
        };
        self.email = account.email;
        self.password = account.password;
        self.character = account.character;
        self.remember_email = account.remember_email;
        self.remember_password = account.remember_password;
        self.auto_login = account.auto_login;
        self.watchlist = account.watchlist;
    }

    /// Index of the saved account with this email, compared without case.
    pub fn account_index_for_email(&self, email: &str) -> Option<usize> {
        let wanted = email.trim();
        self.accounts
            .iter()
            .position(|account| account.email.trim().eq_ignore_ascii_case(wanted))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn close_to_tray_is_opt_in_when_no_preference_is_saved() {
        assert!(!ClientConfig::default().close_to_tray);
        assert!(!ClientConfig::parse("character=Amala\n").close_to_tray);
    }

    #[test]
    fn notify_disconnect_defaults_to_enabled() {
        assert!(ClientConfig::default().notify_disconnect);
        assert!(ClientConfig::parse("character=Amala\n").notify_disconnect);
    }

    #[test]
    fn legacy_single_login_becomes_the_first_account() {
        let cfg = ClientConfig::parse(
            "email=one@example.com\npassword=secret\ncharacter=Amala\nremember_password=true\n",
        );
        assert_eq!(cfg.accounts.len(), 1);
        assert_eq!(cfg.accounts[0].email, "one@example.com");
        assert_eq!(cfg.accounts[0].password, "secret");
        assert_eq!(cfg.accounts[0].character, "Amala");
        assert_eq!(cfg.active_account, 0);
        // The legacy keys follow the active account.
        assert_eq!(cfg.email, "one@example.com");
        assert_eq!(cfg.character, "Amala");
    }

    #[test]
    fn legacy_login_with_email_not_remembered_keeps_the_address_for_this_run() {
        let cfg = ClientConfig::parse("remember_email=false\nemail=one@example.com\n");
        assert!(!cfg.remember_email);
        assert_eq!(cfg.accounts.len(), 1);
        assert_eq!(cfg.accounts[0].email, "one@example.com");
        assert!(!cfg.accounts[0].remember_email);
        assert_eq!(cfg.email, "one@example.com");
    }

    #[test]
    fn remember_email_off_survives_a_restart() {
        let cfg = ClientConfig::parse("remember_email=false\nemail=one@example.com\n");
        assert!(!cfg.remember_email);

        // The first save keeps the choice and writes no address.
        let text = cfg.serialize();
        assert!(text.contains("remember_email=false"), "{text}");
        assert!(!text.contains("one@example.com"), "{text}");

        // The next start must not switch the choice back on.
        let again = ClientConfig::parse(&text);
        assert!(!again.remember_email);
        assert_eq!(again.accounts.len(), 1);
        assert!(!again.accounts[0].remember_email);
    }

    #[test]
    fn multiple_accounts_roundtrip() {
        let mut cfg = ClientConfig::default();
        cfg.accounts = vec![
            SavedAccount {
                email: "one@example.com".to_owned(),
                password: "first".to_owned(),
                remember_email: true,
                remember_password: true,
                auto_login: true,
                character: "Amala".to_owned(),
                watchlist: vec!["Alice".to_owned()],
            },
            SavedAccount {
                email: "two@example.com".to_owned(),
                password: "second".to_owned(),
                remember_email: true,
                remember_password: false,
                auto_login: false,
                character: "Tactful".to_owned(),
                watchlist: vec!["Bob".to_owned(), "Cara".to_owned()],
            },
        ];
        cfg.active_account = 1;

        let parsed = ClientConfig::parse(&cfg.serialize());
        assert_eq!(parsed.accounts.len(), 2);
        assert_eq!(parsed.accounts[0], cfg.accounts[0]);
        assert_eq!(parsed.accounts[1].email, "two@example.com");
        assert_eq!(parsed.accounts[1].character, "Tactful");
        // A password the user chose not to remember is never written to disk.
        assert_eq!(parsed.accounts[1].password, "");
        assert!(!parsed.accounts[1].remember_password);
        assert_eq!(parsed.active_account, 1);
        assert_eq!(parsed.email, "two@example.com");
        assert_eq!(parsed.character, "Tactful");
        // Every account keeps its own Pounce watch list.
        assert_eq!(parsed.accounts[0].watchlist, vec!["Alice"]);
        assert_eq!(parsed.accounts[1].watchlist, vec!["Bob", "Cara"]);
    }

    #[test]
    fn legacy_watch_list_moves_to_the_active_account() {
        let cfg = ClientConfig::parse("email=one@example.com\nwatch=Alice,Bob\n");
        assert_eq!(cfg.accounts[0].watchlist, vec!["Alice", "Bob"]);
    }

    #[test]
    fn unsaved_account_is_never_written_to_disk() {
        let mut cfg = ClientConfig::default();
        cfg.accounts = vec![
            SavedAccount {
                email: "keep@example.com".to_owned(),
                password: "keep-secret".to_owned(),
                ..SavedAccount::default()
            },
            SavedAccount {
                email: "private@example.com".to_owned(),
                password: "private-secret".to_owned(),
                remember_email: false,
                ..SavedAccount::default()
            },
        ];
        cfg.active_account = 1;

        let text = cfg.serialize();
        assert!(text.contains("keep@example.com"));
        assert!(!text.contains("private@example.com"));
        assert!(!text.contains("private-secret"));

        let parsed = ClientConfig::parse(&text);
        assert_eq!(parsed.accounts.len(), 1);
        assert_eq!(parsed.accounts[0].email, "keep@example.com");
    }

    #[test]
    fn two_windows_keep_each_others_accounts() {
        let dir = std::env::temp_dir().join(format!(
            "furcadia-native-two-windows-{}-{}",
            std::process::id(),
            new_sync_device_id()
        ));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("config.ini");

        // Window A starts from an empty file and saves its account.
        let mut window_a = ClientConfig::default();
        window_a.accounts = vec![SavedAccount {
            email: "a@example.com".to_owned(),
            password: "a-pass".to_owned(),
            ..SavedAccount::default()
        }];
        window_a.save_merged(&path, &[]).unwrap();

        // Window B was already open with its own account and saves afterwards.
        let mut window_b = ClientConfig::default();
        window_b.accounts = vec![SavedAccount {
            email: "b@example.com".to_owned(),
            password: "b-pass".to_owned(),
            ..SavedAccount::default()
        }];
        window_b.save_merged(&path, &[]).unwrap();

        // Both logins survive, so the next start shows both account tabs.
        let text = fs::read_to_string(&path).unwrap();
        let merged = ClientConfig::parse(&text);
        assert_eq!(merged.accounts.len(), 2);
        assert!(merged
            .accounts
            .iter()
            .any(|account| account.email == "a@example.com" && account.password == "a-pass"));
        assert!(merged
            .accounts
            .iter()
            .any(|account| account.email == "b@example.com" && account.password == "b-pass"));

        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn merge_keeps_the_accounts_of_another_window() {
        let mut mine = ClientConfig::default();
        mine.accounts = vec![SavedAccount {
            email: "mine@example.com".to_owned(),
            password: "mine-pass".to_owned(),
            ..SavedAccount::default()
        }];
        let mut on_disk = ClientConfig::default();
        on_disk.accounts = vec![
            SavedAccount {
                email: "mine@example.com".to_owned(),
                password: "stale".to_owned(),
                ..SavedAccount::default()
            },
            SavedAccount {
                email: "other-window@example.com".to_owned(),
                password: "other-pass".to_owned(),
                ..SavedAccount::default()
            },
        ];

        mine.merge_accounts_from(&on_disk, &[]);
        assert_eq!(mine.accounts.len(), 2);
        // The account this window is using keeps the password typed here.
        assert_eq!(mine.accounts[0].password, "mine-pass");
        assert_eq!(mine.accounts[1].email, "other-window@example.com");
    }

    #[test]
    fn merge_takes_the_file_copy_of_other_accounts() {
        let mut mine = ClientConfig::default();
        mine.accounts = vec![
            SavedAccount {
                email: "mine@example.com".to_owned(),
                ..SavedAccount::default()
            },
            SavedAccount {
                email: "shared@example.com".to_owned(),
                character: "Old".to_owned(),
                ..SavedAccount::default()
            },
        ];
        mine.active_account = 0;
        let mut on_disk = ClientConfig::default();
        on_disk.accounts = vec![SavedAccount {
            email: "shared@example.com".to_owned(),
            character: "Newer".to_owned(),
            ..SavedAccount::default()
        }];

        mine.merge_accounts_from(&on_disk, &[]);
        assert_eq!(mine.accounts.len(), 2);
        assert_eq!(mine.accounts[1].character, "Newer");
    }

    #[test]
    fn merge_does_not_bring_back_a_dropped_account() {
        let mut mine = ClientConfig::default();
        let mut on_disk = ClientConfig::default();
        on_disk.accounts = vec![SavedAccount {
            email: "gone@example.com".to_owned(),
            ..SavedAccount::default()
        }];

        mine.merge_accounts_from(&on_disk, &["gone@example.com".to_owned()]);
        assert!(mine.accounts.is_empty());
    }

    #[test]
    fn active_account_is_picked_by_email_not_position() {
        let text = "account.email=a@example.com\naccount.email=b@example.com\naccount.email=c@example.com\nactive_account=0\nactive_account_email=c@example.com\n";
        let cfg = ClientConfig::parse(text);
        assert_eq!(cfg.active_account, 2);
        assert_eq!(cfg.email, "c@example.com");
    }

    #[test]
    fn account_lookup_ignores_email_case() {
        let mut cfg = ClientConfig::default();
        cfg.accounts = vec![SavedAccount {
            email: "Player@Example.com".to_owned(),
            ..SavedAccount::default()
        }];
        assert_eq!(cfg.account_index_for_email("player@example.com"), Some(0));
        assert_eq!(cfg.account_index_for_email("other@example.com"), None);
    }

    #[test]
    fn shared_snapshot_has_no_accounts_or_passwords() {
        let dir = std::env::temp_dir().join(format!(
            "furcadia-native-test-{}-{}",
            std::process::id(),
            new_sync_device_id()
        ));
        fs::create_dir_all(&dir).unwrap();
        let mut cfg = ClientConfig::default();
        cfg.sync_folder = dir.display().to_string();
        cfg.sync_device_id = "device-test".to_owned();
        cfg.accounts = vec![SavedAccount {
            email: "player@example.com".to_owned(),
            password: "secret".to_owned(),
            ..SavedAccount::default()
        }];
        cfg.save(&dir.join("config.ini")).unwrap();
        cfg.save_shared_settings().unwrap();

        let shared = fs::read_to_string(dir.join("settings-device-test.ini")).unwrap();
        assert!(!shared.contains("player@example.com"));
        assert!(!shared.contains("secret"));
        assert!(!shared.contains("account.email"));
        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn config_roundtrip() {
        let cfg = ClientConfig {
            accounts: vec![SavedAccount {
                email: "user@example.com".into(),
                password: "secret".into(),
                remember_email: true,
                remember_password: true,
                auto_login: false,
                character: "Tactful".into(),
                watchlist: vec!["Alice".into(), "Bob".into()],
            }],
            active_account: 0,
            email: "user@example.com".into(),
            character: "Tactful".into(),
            password: "secret".into(),
            remember_email: true,
            remember_password: true,
            auto_login: false,
            watchlist: vec!["Alice".into(), "Bob".into()],
            logging_enabled: false,
            log_whispers: true,
            shared_logs_mode: false,
            log_retention_days: 30,
            notify_enabled: true,
            notify_whisper: true,
            notify_pounce: false,
            notify_mention: true,
            notify_disconnect: false,
            notify_only_unfocused: false,
            notify_popup_style: "Both".into(),
            notify_urgency: "Critical".into(),
            notify_timeout_secs: 12,
            flash_taskbar_on_message: false,
            flash_taskbar_on_main_chat: true,
            blink_tray_on_alert: false,
            mention_nicknames: "Aur, Bear".into(),
            mention_nicknames_by_character: std::collections::BTreeMap::from([
                ("tactful".into(), "Aur, Bear".into()),
                ("aureus".into(), "Aureus nicknames".into()),
            ]),
            sound_enabled: false,
            music_enabled: true,
            minimize_to_tray: true,
            close_to_tray: true,
            font_family: "Fixedsys".into(),
            font_size: 16,
            chat_font_size: 15,
            chat_text_color: 0xaabbcc,
            input_text_color: 0xddeeff,
            my_speech_color: 0x112233,
            bracket_text_color: 0x223344,
            emote_text_color: 0x334455,
            whisper_text_color: 0x445566,
            emit_text_color: 0x556677,
            shout_text_color: 0x667788,
            roll_text_color: 0x778899,
            success_text_color: 0x8899aa,
            warning_text_color: 0x99aabb,
            error_text_color: 0xbbccdd,
            tab_active_bg: 0x102030,
            tab_active_text: 0x203040,
            tab_unread_bg: 0x304050,
            tab_unread_text: 0x405060,
            tab_inactive_bg: 0x506070,
            tab_inactive_text: 0x607080,
            custom_ui_bg: true,
            chat_bg_color: 0x050607,
            panel_bg_color: 0x08090a,
            accent_color: 0x0b0c0d,
            autocorrect: true,
            anim_mode: "Half".into(),
            theme: "DragonHoard".into(),
            show_avatar_names: false,
            pounce_visible: false,
            pounce_detached: true,
            pounce_show_offline: false,
            show_debug_packets: true,
            whisper_open_tab_on_incoming: false,
            whisper_emote_in_whisper: true,
            whisper_timestamps: false,
            whisper_timestamps_24h: true,
            replace_you_say: true,
            dream_bookmarks: vec!["furc://pmfurn".into()],
            ignore_list: vec!["Harry|Hardacre".into(), "Bob".into()],
            limit_view_range: false,
            allow_dream_skins: false,
            portrait_size: 96,
            check_updates_on_startup: false,
            first_setup_done: true,
            dice_roll: "1d100".into(),
            sync_folder: String::new(),
            sync_device_id: String::new(),
            sync_updated_at: 0,
            window_width: 1200,
            window_height: 800,
            window_maximized: false,
            window_title_bar: false,
            character_portraits: std::collections::BTreeMap::from([
                ("amaladevi".into(), 248815),
                ("aureusktharr".into(), 257927),
            ]),
            character_species: std::collections::BTreeMap::from([("aureusktharr".into(), 96)]),
        };
        let s = cfg.serialize();
        let parsed = ClientConfig::parse(&s);
        assert_eq!(cfg, parsed);
    }

    #[test]
    fn legacy_config_without_extended_colors_uses_defaults() {
        let parsed = ClientConfig::parse("chat_text_color=010203\ntheme=KitterMagic\n");
        let defaults = ClientConfig::default();
        assert_eq!(parsed.chat_text_color, 0x010203);
        assert_eq!(parsed.theme, "KitterMagic");
        assert_eq!(parsed.bracket_text_color, defaults.bracket_text_color);
        assert_eq!(parsed.tab_active_bg, defaults.tab_active_bg);
        assert_eq!(parsed.tab_unread_bg, defaults.tab_unread_bg);
        assert!(!parsed.custom_ui_bg);
        assert_eq!(parsed.chat_bg_color, defaults.chat_bg_color);
        assert!(parsed.character_portraits.is_empty());
    }

    #[test]
    fn legacy_mention_nicknames_migrate_to_the_saved_character() {
        let parsed = ClientConfig::parse(
            "character=Amala\nmention_nicknames=Amala, Little Dragon\n",
        );
        assert_eq!(
            parsed.mention_nicknames_by_character.get("amala"),
            Some(&"Amala, Little Dragon".to_owned())
        );

        let roundtrip = ClientConfig::parse(&parsed.serialize());
        assert_eq!(
            roundtrip.mention_nicknames_by_character.get("amala"),
            Some(&"Amala, Little Dragon".to_owned())
        );
    }

    #[test]
    fn character_portraits_parse_ignores_invalid_and_merges_shared() {
        let mut local = ClientConfig::parse(
            "character_portraits=Amala|Devi:248815,badentry,:10,zero:0,Fulkor:notnum\n",
        );
        assert_eq!(
            local.character_portraits,
            std::collections::BTreeMap::from([("amaladevi".into(), 248_815)])
        );

        let shared = ClientConfig {
            character_portraits: std::collections::BTreeMap::from([
                ("aureusktharr".into(), 257_927),
                ("amaladevi".into(), 999_001),
            ]),
            ..ClientConfig::default()
        };
        local.apply_shared_settings(&shared);
        assert_eq!(
            local.character_portraits,
            std::collections::BTreeMap::from([
                ("amaladevi".into(), 999_001),
                ("aureusktharr".into(), 257_927),
            ])
        );
    }

    #[test]
    fn whisper_timestamps_default_on_and_can_be_disabled() {
        assert!(ClientConfig::default().whisper_timestamps);
        assert!(!ClientConfig::parse("whisper_timestamps=false\n").whisper_timestamps);
        assert!(ClientConfig::parse(&ClientConfig::default().serialize()).whisper_timestamps);
    }

    #[test]
    fn whisper_timestamps_24h_defaults_off_and_syncs() {
        assert!(!ClientConfig::default().whisper_timestamps_24h);
        assert!(ClientConfig::parse("whisper_timestamps_24h=true\n").whisper_timestamps_24h);
        let roundtrip = ClientConfig::parse(&ClientConfig::default().serialize());
        assert!(!roundtrip.whisper_timestamps_24h);
        let mut local = ClientConfig::default();
        let shared = ClientConfig {
            whisper_timestamps_24h: true,
            ..ClientConfig::default()
        };
        local.apply_shared_settings(&shared);
        assert!(local.whisper_timestamps_24h);
    }

    #[test]
    fn replace_you_say_defaults_off_and_syncs() {
        assert!(!ClientConfig::default().replace_you_say);
        assert!(ClientConfig::parse("replace_you_say=true\n").replace_you_say);
        let roundtrip = ClientConfig::parse(&ClientConfig::default().serialize());
        assert!(!roundtrip.replace_you_say);
        let mut local = ClientConfig::default();
        let shared = ClientConfig {
            replace_you_say: true,
            ..ClientConfig::default()
        };
        local.apply_shared_settings(&shared);
        assert!(local.replace_you_say);
    }

    #[test]
    fn notification_popup_settings_normalize_and_default() {
        let defaults = ClientConfig::default();
        assert_eq!(defaults.notify_popup_style, "System");
        assert_eq!(defaults.notify_urgency, "Normal");
        assert_eq!(defaults.notify_timeout_secs, 0);

        let parsed = ClientConfig::parse(
            "notify_popup_style=in-app\nnotify_urgency=critical\nnotify_timeout_secs=45\n",
        );
        assert_eq!(parsed.notify_popup_style, "InApp");
        assert_eq!(parsed.notify_urgency, "Critical");
        assert_eq!(parsed.notify_timeout_secs, 45);

        let invalid =
            ClientConfig::parse("notify_popup_style=bogus\nnotify_urgency=loud\nnotify_timeout_secs=999\n");
        assert_eq!(invalid.notify_popup_style, "System");
        assert_eq!(invalid.notify_urgency, "Normal");
        assert_eq!(invalid.notify_timeout_secs, 120);
    }

    #[test]
    fn window_title_bar_defaults_to_off_and_survives_a_save() {
        // The way back to a normal window lives on disk, so a desktop where a borderless
        // window cannot be moved can recover without editing code.
        assert!(!ClientConfig::default().window_title_bar);

        let dir = std::env::temp_dir().join(format!(
            "furcadia-native-title-bar-{}-{}",
            std::process::id(),
            new_sync_device_id()
        ));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("config.ini");

        let mut cfg = ClientConfig::default();
        cfg.window_title_bar = true;
        cfg.save(&path).unwrap();
        assert!(ClientConfig::load(&path).unwrap().window_title_bar);

        // A file written before the setting existed reads as off, so an old config keeps
        // the borderless window.
        fs::write(&path, "window_width=900\nwindow_height=700\n").unwrap();
        assert!(!ClientConfig::load(&path).unwrap().window_title_bar);

        let _ = fs::remove_dir_all(&dir);
    }
}
