//! The settings: a page of the main window since Step 18c (ADR-073). This names the parts of
//! it that links point at; the window itself is `main_window`.

use serde::{Deserialize, Serialize};
use specta::Type;
use tauri::AppHandle;
use tauri_specta::Event;

use crate::main_window;

/// A part of the settings the panel's, the tray's and the widget's calls to action point at.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum SettingsSection {
    General,
    /// Claude Code folders (`CLAUDE_CONFIG_DIR`).
    Accounts,
    /// Installing the statusline bridge.
    Statusline,
    /// Consent for the usage API.
    Api,
    Diagnostics,
    /// About: a found update and "Install and restart".
    Updates,
    /// General: the compact strip (Step 18).
    Widget,
    /// Data sources: the plan fee the overview's plan value compares with (Step 15b).
    Plan,
}

impl SettingsSection {
    /// The name in the page's URL fragment (`main.html#settings?section=api`); the same as the
    /// serialized form.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::General => "general",
            Self::Accounts => "accounts",
            Self::Statusline => "statusline",
            Self::Api => "api",
            Self::Diagnostics => "diagnostics",
            Self::Updates => "updates",
            Self::Widget => "widget",
            Self::Plan => "plan",
        }
    }
}

/// Sent to an open main window that should show the settings: on `0`, or as they are when it is
/// `None`. A new window reads the section from its URL fragment.
#[derive(Debug, Clone, Serialize, Type, Event)]
pub struct SettingsSectionRequested(pub Option<SettingsSection>);

/// Shows the main window on the settings, creating it if needed.
pub fn show(app: &AppHandle, section: Option<SettingsSection>) -> tauri::Result<()> {
    main_window::show_target(app, Some(main_window::Target::Settings(section)))
}
