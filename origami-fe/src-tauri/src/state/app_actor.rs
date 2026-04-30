// BSM-CODE: Actor-based state management.
// Instead of React's Virtual DOM, state changes propagate via Rust actors.
// All state is RAM-resident — never written to disk (Zero-Trace, Article II).

use std::sync::Mutex;
use serde::{Deserialize, Serialize};

/// Available views in the Origami.FE IDE.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(rename_all = "snake_case")]
pub enum View {
    #[default]
    Home,
    ProjectBuilder,
    ComponentCrafter,
    Recall,
    Settings,
    Documentation,
    Pipeline,
    AgentMonitor,
    Scoreboard,
    OutputConsole,
}

impl View {
    pub fn from_str(s: &str) -> Self {
        match s {
            "project_builder" | "build" => View::ProjectBuilder,
            "component_crafter" | "crafter" | "craft" => View::ComponentCrafter,
            "recall" => View::Recall,
            "settings" => View::Settings,
            "docs" | "documentation" => View::Documentation,
            "pipeline" => View::Pipeline,
            "agent_monitor" | "agents" => View::AgentMonitor,
            "scoreboard" | "score" => View::Scoreboard,
            "output_console" | "output" => View::OutputConsole,
            _ => View::Home,
        }
    }
    pub fn as_str(&self) -> &'static str {
        match self {
            View::Home             => "home",
            View::ProjectBuilder   => "project_builder",
            View::ComponentCrafter => "component_crafter",
            View::Recall           => "recall",
            View::Settings         => "settings",
            View::Documentation    => "docs",
            View::Pipeline         => "pipeline",
            View::AgentMonitor     => "agent_monitor",
            View::Scoreboard       => "scoreboard",
            View::OutputConsole    => "output_console",
        }
    }
}

/// Global application actor — the single source of truth for UI state.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AppActor {
    pub is_loading: bool,
    pub active_project_id: Option<String>,
    pub sidebar_visible: bool,
    pub theme_is_dark: bool,
    pub notifications_count: u32,
    pub current_view: View,
    pub editor_font_size: u8,
    pub accordion_connected: bool,
}

impl AppActor {
    pub fn new() -> Self {
        Self {
            sidebar_visible: true,
            theme_is_dark: true,
            editor_font_size: crate::config::constants::EDITOR_FONT_DEFAULT,
            ..Default::default()
        }
    }

    /// Reset to factory defaults — called by flush_memoir (Zero-Trace cleanup).
    pub fn empty() -> Self {
        Self::new()
    }

    /// Toggle sidebar visibility.
    pub fn toggle_sidebar(&mut self) {
        self.sidebar_visible = !self.sidebar_visible;
    }

    /// Set the active project (increments notification counter).
    pub fn set_active_project(&mut self, project_id: String) {
        self.active_project_id = Some(project_id);
        self.notifications_count = self.notifications_count.saturating_add(1);
    }

    /// Navigate to a different view.
    pub fn navigate(&mut self, view: View) {
        self.current_view = view;
    }

    /// Set loading state.
    pub fn set_loading(&mut self, loading: bool) {
        self.is_loading = loading;
    }

    /// Adjust editor font size within safe bounds.
    pub fn resize_font(&mut self, delta: i8) {
        use crate::config::constants::{EDITOR_FONT_MAX, EDITOR_FONT_MIN};
        let new_size = ((self.editor_font_size as i16) + (delta as i16))
            .clamp(EDITOR_FONT_MIN as i16, EDITOR_FONT_MAX as i16) as u8;
        self.editor_font_size = new_size;
    }
}

/// Thread-safe global app state wrapper.
pub type AppState = Mutex<AppActor>;
