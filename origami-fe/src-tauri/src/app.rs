// AUTARCH Origami-FE — IdeApp (eframe::App)
// BSM-C v7.0.0 | Zero Tauri | Pure egui | Native binary + WASM
//
// Layout:
//   ┌──────────────────────────────────────────────┐
//   │             HEADER (44px)                    │
//   ├──────────┬───────────────────────────────────┤
//   │ SIDEBAR  │   MAIN PANEL (View router)        │
//   │ (200px)  │                                   │
//   ├──────────┴───────────────────────────────────┤
//   │             STATUS BAR (22px)                │
//   └──────────────────────────────────────────────┘

use egui::{CentralPanel, Context, SidePanel, TopBottomPanel};
use crate::config::{constants::*, theme};
use crate::ipc::commands::{PipelineRequest, PipelineResponse};
use crate::state::{AppActor, ToastSystem, View};
use crate::state::project_store::ProjectStore;

/// A recalled RAMemory pattern displayed in the Recall view.
#[derive(Debug, Clone)]
pub struct RecallEntry {
    pub id:          String,
    pub description: String,
    pub namespace:   String,
    pub tags:        Vec<String>,
    pub preview:     String,
}

/// Per-gate result from the last Nine Gates crucible run.
///
/// Populated by the `POST /api/v1/validate` accordion-be endpoint.
/// Drives the Scoreboard per-gate breakdown grid (TARGET 2 UI).
#[derive(Debug, Clone)]
pub struct GateResult {
    pub gate:       u8,
    pub name:       String,
    pub passed:     bool,
    /// Flat violation messages for this gate.
    pub violations: Vec<String>,
}

// ── Component Crafter types ───────────────────────────────────────────────────

/// Primitive type choices for a crafted component field.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FieldType {
    Str,        // String
    Bool,
    F32,
    F64,
    U64,
    Usize,
    VecStr,     // Vec<String>
    OptionStr,  // Option<String>
}

impl FieldType {
    pub fn as_rust(&self) -> &'static str {
        match self {
            FieldType::Str       => "String",
            FieldType::Bool      => "bool",
            FieldType::F32       => "f32",
            FieldType::F64       => "f64",
            FieldType::U64       => "u64",
            FieldType::Usize     => "usize",
            FieldType::VecStr    => "Vec<String>",
            FieldType::OptionStr => "Option<String>",
        }
    }

    pub fn default_val(&self) -> &'static str {
        match self {
            FieldType::Str       => "String::new()",
            FieldType::Bool      => "false",
            FieldType::F32       => "0.0",
            FieldType::F64       => "0.0",
            FieldType::U64       => "0",
            FieldType::Usize     => "0",
            FieldType::VecStr    => "Vec::new()",
            FieldType::OptionStr => "None",
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s {
            "bool"           => FieldType::Bool,
            "f32"            => FieldType::F32,
            "f64"            => FieldType::F64,
            "u64"            => FieldType::U64,
            "usize"          => FieldType::Usize,
            "Vec<String>"    => FieldType::VecStr,
            "Option<String>" => FieldType::OptionStr,
            _                => FieldType::Str,
        }
    }
}

/// A single field in a crafted component spec.
#[derive(Debug, Clone)]
pub struct CrafterField {
    pub name: String,
    pub ty:   FieldType,
}

/// RAM-only pipeline/agent event shown in Agent Monitor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AgentEventStatus {
    Running,
    Success,
    Warning,
    Error,
    Info,
}

#[derive(Debug, Clone)]
pub struct AgentEvent {
    pub stage:   String,
    pub agent:   String,
    pub status:  AgentEventStatus,
    pub summary: String,
}

/// Top-level IDE application — owns all state, no globals, no singletons.
pub struct IdeApp {
    pub actor:    AppActor,
    pub projects: ProjectStore,
    pub toasts:   ToastSystem,

    // ── Build / NLP panel ─────────────────────────────────────────────────────
    pub intent_buf:        String,
    pub project_name_buf:  String,
    pub write_to_disk:     bool,
    pub run_validate:      bool,
    pub run_sign:          bool,
    pub generated_files:   Vec<(String, String)>,
    pub file_fold:         Vec<bool>,
    pub pipeline_log:      Vec<String>,
    pub pipeline_running:  bool,
    pub pipeline_stage:    usize,
    pub sovereignty_score: f64,
    pub zero_trace:        bool,
    pub crystal_markers:   Vec<String>,

    // ── RAMemory Recall panel ─────────────────────────────────────────────────
    pub recall_query:   String,
    pub recall_results: Vec<RecallEntry>,
    /// RAM-resident semantic code vault (Article II — Zero-Trace).
    /// Queried directly in the Recall view for both native and WASM targets.
    pub semantic_vault: eduba_library::memory::SemanticVault,

    // ── Nine Gates validation results ─────────────────────────────────────────
    /// Per-gate results from the last crucible run — drives the Scoreboard grid.
    pub gate_results:   Vec<GateResult>,
    pub agent_events:   Vec<AgentEvent>,

    // ── Genesis artifact signing ───────────────────────────────────────────────
    /// `None` = no signing attempted; `Some(true)` = verified; `Some(false)` = FORGERY.
    pub sig_verified:   Option<bool>,

    // ── Intent classification ─────────────────────────────────────────────────
    /// Venice-classified compilation level label ("L0 — Raw Intent", etc.).
    /// Updated after each successful classify_intent() call.
    pub detected_level: Option<String>,

    // ── AI Highway live counters (updated after each pipeline run) ───────────
    /// Total L2 marker packets processed since session start.
    pub highway_packets_routed: u64,
    /// Packets elevated to a higher intelligence level.
    pub highway_elevated:       u64,
    /// Packets rejected by TollGate (sovereignty < threshold, banned namespace, etc.).
    pub highway_rejected:       u64,

    // ── Component Crafter ─────────────────────────────────────────────────────
    pub crafter_name:           String,
    pub crafter_fields:         Vec<CrafterField>,
    pub crafter_derive_clone:   bool,
    pub crafter_derive_debug:   bool,
    pub crafter_derive_default: bool,
    pub crafter_derive_serde:   bool,
    pub crafter_fn_new:         bool,
    pub crafter_fn_update:      bool,
    pub crafter_fn_clear:       bool,
    pub crafter_output:         Vec<(String, String)>,
    pub crafter_fold:           Vec<bool>,

    // ── Settings ──────────────────────────────────────────────────────────────
    pub be_url:         String,   // Accordion-BE HTTP base URL
    pub venice_key_buf: String,   // RAM-only (Zero-Trace Article II)
    pub passphrase_buf: String,   // RAM-only (Zero-Trace Article II)
    pub dev_mode:       bool,
    pub session_active: bool,

    // ── Background pipeline channel (result receiver, both native + WASM) ─────
    pub pipeline_rx: std::sync::mpsc::Receiver<PipelineResponse>,
    // Sender half kept alive here; a fresh pair is created each run_pipeline call.
    _pipeline_tx:    std::sync::mpsc::Sender<PipelineResponse>,
}

impl IdeApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        // Apply AUTARCH sovereign dark theme.
        theme::apply(&cc.egui_ctx);

        // Bump monospace size — egui built-in, no external TTF asset needed.
        let mut style = (*cc.egui_ctx.style()).clone();
        style.text_styles.insert(
            egui::TextStyle::Monospace,
            egui::FontId::new(12.0, egui::FontFamily::Monospace),
        );
        cc.egui_ctx.set_style(style);

        let (_tx, rx) = std::sync::mpsc::channel::<PipelineResponse>();
        Self {
            actor:    AppActor::new(),
            projects: ProjectStore::new(),
            toasts:   ToastSystem::new(),
            intent_buf:        String::new(),
            project_name_buf:  "sovereign-app".to_string(),
            write_to_disk:     false,
            run_validate:      false,
            run_sign:          false,
            generated_files:   Vec::new(),
            file_fold:         Vec::new(),
            pipeline_log:      Vec::new(),
            pipeline_running:  false,
            pipeline_stage:    0,
            sovereignty_score: 0.0,
            zero_trace:        true,
            crystal_markers:   Vec::new(),
            recall_query:      String::new(),
            recall_results:    Vec::new(),
            semantic_vault:    eduba_library::memory::SemanticVault::new(),
            gate_results:           Vec::new(),
            agent_events:           Vec::new(),
            sig_verified:           None,
            detected_level:         None,
            highway_packets_routed: 0,
            highway_elevated:       0,
            highway_rejected:       0,
            crafter_name:           String::new(),
            crafter_fields:         Vec::new(),
            crafter_derive_clone:   true,
            crafter_derive_debug:   true,
            crafter_derive_default: false,
            crafter_derive_serde:   false,
            crafter_fn_new:         true,
            crafter_fn_update:      false,
            crafter_fn_clear:       false,
            crafter_output:         Vec::new(),
            crafter_fold:           Vec::new(),
            be_url:            ACCORDION_BE_DEFAULT.to_string(),
            venice_key_buf:    String::new(),
            passphrase_buf:    "dev-passphrase".to_string(),
            dev_mode:          true,
            session_active:    false,
            pipeline_rx: rx,
            _pipeline_tx: _tx,
        }
    }

    // ── Pipeline dispatch ─────────────────────────────────────────────────────

    /// Kick off a pipeline run. Creates a fresh channel, stores the receiver,
    /// dispatches work to background (native thread / WASM future).
    pub fn run_pipeline(&mut self) {
        let (tx, rx) = std::sync::mpsc::channel::<PipelineResponse>();
        self.pipeline_rx      = rx;
        self.pipeline_running = true;
        self.pipeline_stage   = 0;
        self.pipeline_log.clear();
        self.agent_events.clear();
        self.pipeline_log.push("[L0] RamGenie: dispatching intent…".to_string());
        self.agent_events.push(AgentEvent {
            stage: "L0".to_string(),
            agent: "RAMGENIE".to_string(),
            status: AgentEventStatus::Running,
            summary: format!("Dispatching build for '{}'", self.project_name_buf),
        });

        let req = PipelineRequest {
            intent:       self.intent_buf.clone(),
            project_name: self.project_name_buf.clone(),
            write:        self.write_to_disk,
            validate:     self.run_validate,
            sign:         self.run_sign,
            passphrase:   self.passphrase_buf.clone(),
            dev_mode:     self.dev_mode,
            // Zero-Trace: key stays RAM-only, never serialised to disk (Article II)
            venice_key:   if self.venice_key_buf.is_empty() {
                None
            } else {
                Some(self.venice_key_buf.clone())
            },
        };

        #[cfg(not(target_arch = "wasm32"))]
        crate::ipc::commands::dispatch_pipeline(req, tx);

        #[cfg(target_arch = "wasm32")]
        crate::ipc::commands::dispatch_pipeline(req, tx, self.be_url.clone());
    }

    // ── Poll pipeline channel (called every frame while running) ──────────────
    fn poll_pipeline(&mut self, ctx: &Context) {
        use std::sync::mpsc::TryRecvError;
        match self.pipeline_rx.try_recv() {
            Ok(resp) => self.apply_response(resp, ctx),
            Err(TryRecvError::Empty)        => {}
            Err(TryRecvError::Disconnected) => { self.pipeline_running = false; }
        }
    }

    fn apply_response(&mut self, resp: PipelineResponse, ctx: &Context) {
        let packet_count = resp.crystal_markers.len() as u64;
        let agent_events = build_agent_events(&resp);
        let run_succeeded =
            resp.sovereignty_score > 0.0 || !resp.files.is_empty() || !resp.crystal_markers.is_empty();
        self.pipeline_running  = false;
        self.pipeline_stage    = 4;
        self.sovereignty_score = resp.sovereignty_score;
        self.zero_trace        = resp.zero_trace;
        self.crystal_markers   = resp.crystal_markers;
        self.pipeline_log.extend(resp.log);
        self.pipeline_log.push(format!(
            "Validation: {} | Signing: {}",
            resp.validation_note, resp.signing_note,
        ));
        self.generated_files = resp.files;
        self.file_fold       = vec![false; self.generated_files.len()];

        use crate::state::project_store::ProjectMetadata;
        self.projects.add(ProjectMetadata {
            id:               uuid_simple(),
            name:             resp.project_name.clone(),
            namespace:        format!("autarch.{}", resp.project_name),
            version:          "1.0.0".to_string(),
            domain:           resp.domain,
            sovereignty_score: resp.sovereignty_score,
            zero_trace:       resp.zero_trace,
            entity_count:     1,
            feature_count:    self.crystal_markers.len(),
            bsm_markers:      resp.bsm_markers,
        });
        // ── Wire the three previously-dead UI fields ──────────────────────────
        // Nine Gates per-gate scoreboard (scoreboard.rs TARGET 2)
        self.gate_results = resp.gate_results.iter().map(|g| GateResult {
            gate:       g.gate,
            name:       g.name.clone(),
            passed:     g.passed,
            violations: g.violations.clone(),
        }).collect();
        self.agent_events = agent_events;

        // Genesis forgery alert (pipeline_view.rs TARGET 1)
        self.sig_verified = resp.sig_verified;

        // Venice compilation level chip (project_builder.rs TARGET 4)
        self.detected_level = resp.detected_level.clone();

        if run_succeeded {
            self.session_active = true;
        }

        // ── AI Highway counters (agent_monitor.rs live tiles) ─────────────────
        // Each crystal marker is one L2 packet routed through the Highway.
        self.highway_packets_routed =
            self.highway_packets_routed.saturating_add(packet_count);
        // Elevated = markers that advanced beyond L2 (non-zero sovereignty score = success path)
        if self.sovereignty_score > 0.0 {
            self.highway_elevated =
                self.highway_elevated.saturating_add(packet_count);
        }
        // Rejected = gate failures (gates that did not pass)
        let rejected = self.gate_results.iter().filter(|g| !g.passed).count() as u64;
        self.highway_rejected = self.highway_rejected.saturating_add(rejected);

        self.toasts.push(
            format!("Build complete: {}", resp.project_name),
            crate::state::ToastKind::Success,
        );
        ctx.request_repaint();
    }
}

impl eframe::App for IdeApp {
    fn update(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        // Poll pipeline result (non-blocking).
        if self.pipeline_running {
            self.poll_pipeline(ctx);
            // Animate pipeline stage indicator at ~5 fps.
            #[cfg(not(target_arch = "wasm32"))]
            {
                use std::time::{SystemTime, UNIX_EPOCH};
                let t = SystemTime::now()
                    .duration_since(UNIX_EPOCH).unwrap_or_default().as_millis();
                self.pipeline_stage = ((t / 600) % 5) as usize;
            }
            ctx.request_repaint_after(std::time::Duration::from_millis(200));
        }

        // Auto-dismiss toasts.
        if self.toasts.tick() { ctx.request_repaint(); }

        // ── Header ────────────────────────────────────────────────────────────
        TopBottomPanel::top("header")
            .exact_height(HEADER_HEIGHT)
            .show(ctx, |ui| { crate::ui::components::header::show(ui, self); });

        // ── Status bar ────────────────────────────────────────────────────────
        TopBottomPanel::bottom("status_bar")
            .exact_height(STATUS_BAR_HEIGHT)
            .show(ctx, |ui| { show_status_bar(ui, self); });

        // ── Sidebar ───────────────────────────────────────────────────────────
        if self.actor.sidebar_visible {
            SidePanel::left("sidebar")
                .exact_width(SIDEBAR_WIDTH)
                .resizable(false)
                .show(ctx, |ui| { crate::ui::components::sidebar::show(ui, self); });
        }

        // ── Main content ──────────────────────────────────────────────────────
        CentralPanel::default().show(ctx, |ui| {
            match self.actor.current_view {
                View::Home          => crate::ui::views::home::show(ui, self),
                View::ProjectBuilder=> crate::ui::views::project_builder::show(ui, self),
                View::ComponentCrafter => crate::ui::views::component_crafter::show(ui, self),
                View::Recall        => crate::ui::views::recall::show(ui, self),
                View::Pipeline      => crate::ui::views::pipeline_view::show(ui, self),
                View::OutputConsole => crate::ui::views::output_console::show(ui, self),
                View::Settings      => crate::ui::views::settings::show(ui, self),
                View::AgentMonitor  => crate::ui::views::agent_monitor::show(ui, self),
                View::Scoreboard    => crate::ui::views::scoreboard::show(ui, self),
                View::Documentation => crate::ui::views::documentation::show(ui, self),
            }
        });

        // ── Toast overlay ─────────────────────────────────────────────────────
        crate::ui::components::toast::show_toasts(ctx, &self.toasts.toasts);
    }
}

// ── Status bar ────────────────────────────────────────────────────────────────
fn show_status_bar(ui: &mut egui::Ui, app: &IdeApp) {
    use crate::config::theme::Theme;
    ui.horizontal(|ui| {
        ui.add_space(8.0);
        let (sc, sl) = if app.session_active {
            (Theme::SUCCESS, "SESSION LIVE")
        } else {
            (Theme::TEXT_MUTED, "NO SESSION")
        };
        ui.label(egui::RichText::new(sl).size(10.0).color(sc).monospace());
        ui.separator();
        let zt = if app.zero_trace { Theme::SUCCESS } else { Theme::ERROR };
        ui.label(egui::RichText::new(
            if app.zero_trace { "ZERO-TRACE ✓" } else { "⚠ TRACE" })
            .size(10.0).color(zt).monospace());
        ui.separator();
        let sc2 = if app.sovereignty_score >= 100.0 { Theme::SUCCESS }
            else if app.sovereignty_score >= 80.0   { Theme::WARNING }
            else { Theme::ERROR };
        ui.label(egui::RichText::new(format!("SOV {:.0}%", app.sovereignty_score))
            .size(10.0).color(sc2).monospace());
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.add_space(8.0);
            ui.label(egui::RichText::new("BSM-C v7.0.0 | Zero Cloud | Nine Gates")
                .size(10.0).color(Theme::TEXT_MUTED).monospace());
        });
    });
}

// ── Helpers ───────────────────────────────────────────────────────────────────
fn uuid_simple() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let t = SystemTime::now().duration_since(UNIX_EPOCH)
        .unwrap_or_default().as_nanos();
    format!("{:032x}", t ^ 0xdeadbeef_cafebabe_u128)
}

fn build_agent_events(resp: &PipelineResponse) -> Vec<AgentEvent> {
    let mut events = Vec::new();

    for line in &resp.log {
        if let Some(event) = agent_event_from_log(line) {
            events.push(event);
        }
    }

    if !resp.validation_note.trim().is_empty() {
        events.push(agent_event_from_note("L4", "CRUCIBLE", &resp.validation_note));
    }

    if !resp.signing_note.trim().is_empty() {
        events.push(agent_event_from_note("L4", "GENESIS", &resp.signing_note));
    }

    if let Some(level) = resp.detected_level.as_deref() {
        events.push(AgentEvent {
            stage: "L1".to_string(),
            agent: "ORACLE".to_string(),
            status: AgentEventStatus::Info,
            summary: format!("Compilation level classified as {level}"),
        });
    }

    if !resp.crystal_markers.is_empty() {
        events.push(AgentEvent {
            stage: "L2".to_string(),
            agent: "HIGHWAY".to_string(),
            status: AgentEventStatus::Success,
            summary: format!(
                "Routed {} crystal marker packet(s) through the intelligence stack",
                resp.crystal_markers.len()
            ),
        });
    }

    if events.is_empty() {
        events.push(AgentEvent {
            stage: "L4".to_string(),
            agent: "PIPELINE".to_string(),
            status: AgentEventStatus::Info,
            summary: "No agent telemetry was emitted for this run".to_string(),
        });
    }

    events
}

fn agent_event_from_log(line: &str) -> Option<AgentEvent> {
    let lower = line.to_ascii_lowercase();
    let (stage, agent, status) = if lower.contains("sovereignty::init()") {
        (
            "BOOT",
            "SOVEREIGNTY",
            if lower.contains("failed") {
                AgentEventStatus::Error
            } else {
                AgentEventStatus::Success
            },
        )
    } else if lower.starts_with("[l0] ramgenie") {
        ("L0", "RAMGENIE", AgentEventStatus::Running)
    } else if lower.starts_with("[l0] venice ai") {
        ("L0", "ORACLE", AgentEventStatus::Success)
    } else if lower.starts_with("[l1]") {
        ("L1", "RAMGENIE", AgentEventStatus::Success)
    } else if lower.starts_with("[l2]") {
        ("L2", "BSM-C", AgentEventStatus::Success)
    } else if lower.starts_with("[l3]") {
        ("L3", "FORGE", AgentEventStatus::Success)
    } else if lower.contains("crucible") {
        (
            "L4",
            "CRUCIBLE",
            if lower.contains("error") || lower.contains("failed") {
                AgentEventStatus::Error
            } else {
                AgentEventStatus::Running
            },
        )
    } else if lower.contains("genesis") {
        (
            "L4",
            "GENESIS",
            if lower.contains("failed") {
                AgentEventStatus::Error
            } else {
                AgentEventStatus::Running
            },
        )
    } else if lower.contains("[error]") {
        ("L4", "PIPELINE", AgentEventStatus::Error)
    } else if lower.contains("complete") {
        ("L4", "PIPELINE", AgentEventStatus::Success)
    } else {
        return None;
    };

    Some(AgentEvent {
        stage: stage.to_string(),
        agent: agent.to_string(),
        status,
        summary: line.to_string(),
    })
}

fn agent_event_from_note(stage: &str, agent: &str, note: &str) -> AgentEvent {
    let lower = note.to_ascii_lowercase();
    let status = if lower.contains("failed") || lower.contains("error") || lower.contains("forgery") {
        AgentEventStatus::Error
    } else if lower.contains("deferred") || lower.contains("skipped") || lower.contains("violations present") {
        AgentEventStatus::Warning
    } else if lower.contains("pass") || lower.contains("clear") || lower.contains("applied") || lower.contains("verified") {
        AgentEventStatus::Success
    } else {
        AgentEventStatus::Info
    };

    AgentEvent {
        stage: stage.to_string(),
        agent: agent.to_string(),
        status,
        summary: note.to_string(),
    }
}
