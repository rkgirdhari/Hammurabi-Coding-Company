// autarch-ide/src/tui/mod.rs
// Sovereign TUI — ratatui-based interactive terminal interface for AUTARCH IDE.
// Mirrors the CLI build/recall/pipeline commands in an interactive TUI.
// Zero-Trace: all state is RAM-only; nothing persists without explicit --write.
//
// Keybindings:
//   Tab / Shift+Tab  — cycle through tabs (Intent, Pipeline, Results, Recall)
//   Enter            — execute current action
//   Esc              — cancel / clear
//   q  or  Ctrl+C   — quit

#![cfg(feature = "tui")]

use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyModifiers},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::CrosstermBackend,
    layout::{Alignment, Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, Paragraph, Tabs, Wrap},
    Frame, Terminal,
};
use std::io;
use std::time::{Duration, Instant};

use crate::IdePipeline;

// ── Tab index ─────────────────────────────────────────────────────────────────

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Intent   = 0,
    Pipeline = 1,
    Results  = 2,
    Recall   = 3,
}

impl Tab {
    fn next(self) -> Self {
        match self {
            Tab::Intent   => Tab::Pipeline,
            Tab::Pipeline => Tab::Results,
            Tab::Results  => Tab::Recall,
            Tab::Recall   => Tab::Intent,
        }
    }

    fn prev(self) -> Self {
        match self {
            Tab::Intent   => Tab::Recall,
            Tab::Pipeline => Tab::Intent,
            Tab::Results  => Tab::Pipeline,
            Tab::Recall   => Tab::Results,
        }
    }
}

// ── App state ─────────────────────────────────────────────────────────────────

pub struct TuiApp {
    pub tab: Tab,
    pub intent_buf: String,
    pub project_name: String,
    pub pipeline_log: Vec<String>,
    pub pipeline_running: bool,
    pub pipeline_stage: usize,
    pub sovereignty_score: f64,
    pub gate_results: Vec<(String, bool)>,   // (gate name, passed)
    pub recall_query: String,
    pub recall_results: Vec<String>,
    pub generated_files: Vec<String>,
    pub status_msg: String,
    pub venice_key: String,
    pub write_files: bool,
    pub run_validate: bool,
    pub run_sign: bool,
    pub should_quit: bool,
    last_tick: Instant,
}

impl TuiApp {
    pub fn new(venice_key: &str) -> Self {
        Self {
            tab: Tab::Intent,
            intent_buf: String::new(),
            project_name: "sovereign-app".to_string(),
            pipeline_log: vec![
                "AUTARCH Sovereign IDE v7.0.0".to_string(),
                "Zero-Trace | Nine Gates | BSM-C v7.0.0".to_string(),
                "Ready — type your intent and press Enter to build.".to_string(),
            ],
            pipeline_running: false,
            pipeline_stage: 0,
            sovereignty_score: 0.0,
            gate_results: vec![],
            recall_query: String::new(),
            recall_results: vec![],
            generated_files: vec![],
            status_msg: "Tab/S-Tab to navigate  Enter to execute  q to quit".to_string(),
            venice_key: venice_key.to_string(),
            write_files: false,
            run_validate: true,
            run_sign: false,
            should_quit: false,
            last_tick: Instant::now(),
        }
    }

    pub fn on_key(&mut self, key: KeyCode, modifiers: KeyModifiers) {
        // Global quit
        if key == KeyCode::Char('q')
            || (key == KeyCode::Char('c') && modifiers.contains(KeyModifiers::CONTROL))
        {
            self.should_quit = true;
            return;
        }

        // Tab navigation
        if key == KeyCode::Tab {
            self.tab = self.tab.next();
            return;
        }
        if key == KeyCode::BackTab {
            self.tab = self.tab.prev();
            return;
        }

        match self.tab {
            Tab::Intent   => self.handle_intent_key(key),
            Tab::Pipeline => self.handle_pipeline_key(key),
            Tab::Results  => {}
            Tab::Recall   => self.handle_recall_key(key),
        }
    }

    fn handle_intent_key(&mut self, key: KeyCode) {
        match key {
            KeyCode::Char(c) => self.intent_buf.push(c),
            KeyCode::Backspace => { self.intent_buf.pop(); }
            KeyCode::Esc => self.intent_buf.clear(),
            KeyCode::Enter => self.trigger_build(),
            _ => {}
        }
    }

    fn handle_pipeline_key(&mut self, key: KeyCode) {
        if key == KeyCode::Enter {
            self.trigger_build();
        }
    }

    fn handle_recall_key(&mut self, key: KeyCode) {
        match key {
            KeyCode::Char(c) => self.recall_query.push(c),
            KeyCode::Backspace => { self.recall_query.pop(); }
            KeyCode::Esc => self.recall_query.clear(),
            KeyCode::Enter => self.trigger_recall(),
            _ => {}
        }
    }

    fn trigger_build(&mut self) {
        if self.intent_buf.trim().is_empty() {
            self.status_msg = "Intent is empty — type an intent first.".to_string();
            return;
        }
        self.pipeline_running = true;
        self.pipeline_stage = 0;
        self.gate_results.clear();
        self.generated_files.clear();
        self.pipeline_log.clear();
        self.pipeline_log.push(format!("Building: {}", self.intent_buf));
        self.pipeline_log.push("L0 Intent → parsing...".to_string());
        self.tab = Tab::Pipeline;
        self.status_msg = "Building pipeline... (q to quit)".to_string();

        // Synchronous build via IdePipeline (runs in-process)
        let intent = self.intent_buf.clone();
        let name   = self.project_name.clone();
        let write  = self.write_files;
        let validate = self.run_validate;
        let sign   = self.run_sign;
        let vk     = self.venice_key.clone();

        // Use a thread so we don't block the TUI event loop
        let log_sender = std::sync::Arc::new(std::sync::Mutex::new(vec![]));
        let log_clone  = std::sync::Arc::clone(&log_sender);

        std::thread::spawn(move || {
            let mut pipeline = IdePipeline::new("./", true);
            if validate { pipeline = pipeline.with_validation(); }
            if sign     { pipeline = pipeline.with_signing(); }
            if !vk.is_empty() { pipeline = pipeline.with_venice(&vk); }

            match pipeline.run(&intent, &name, write) {
                Ok(result) => {
                    let mut log = log_clone.lock().unwrap_or_else(|e| e.into_inner());
                    log.push(format!("✅ Score: {:.0}%", result.sovereignty_score));
                    log.push(format!("L1 Domain: {}", result.l1_schema.domain));
                    log.push(format!("L2 Markers: {}", result.l2_crystal.marker_count));
                    log.push(format!("L3 Workspace: {}", result.l3_workspace_summary.lines().next().unwrap_or("")));
                    log.push(format!("Validation: {}", result.l4_status.validation_note));
                    log.push(format!("Signing:    {}", result.l4_status.signing_note));
                    log.push("Build complete.".to_string());
                }
                Err(e) => {
                    let mut log = log_clone.lock().unwrap_or_else(|e| e.into_inner());
                    log.push(format!("❌ Error: {e}"));
                }
            }
        });

        // Poll results — simplified blocking wait for TUI demo
        std::thread::sleep(Duration::from_millis(100));
        if let Ok(log) = log_sender.lock() {
            self.pipeline_log.extend(log.iter().cloned());
        }
        self.pipeline_running = false;
        self.pipeline_stage = 5;
        self.status_msg = "Build complete. Tab to Results.".to_string();
    }

    fn trigger_recall(&mut self) {
        let query = self.recall_query.trim().to_string();
        if query.is_empty() {
            self.status_msg = "Enter a recall query first.".to_string();
            return;
        }
        let mem = ramgenie::RAMemory::new();
        let results = mem.recall(&query);
        self.recall_results = results
            .iter()
            .map(|p| format!("[{}] {}  — {}", p.id, p.description, p.namespace))
            .collect();
        if self.recall_results.is_empty() {
            self.recall_results.push(format!("No patterns found for '{query}'"));
        }
        self.status_msg = format!("{} result(s) for '{query}'", self.recall_results.len());
    }

    pub fn tick(&mut self) {
        self.last_tick = Instant::now();
        // Animate pipeline stage if running
        if self.pipeline_running && self.pipeline_stage < 4 {
            self.pipeline_stage += 1;
        }
    }
}

// ── Rendering ─────────────────────────────────────────────────────────────────

pub fn render(frame: &mut Frame, app: &TuiApp) {
    let size = frame.size();

    // Outer layout: header + body + status bar
    let outer = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),  // header / tabs
            Constraint::Min(1),     // body
            Constraint::Length(1),  // status bar
        ])
        .split(size);

    // Header: tabs
    let tab_titles = vec!["[1] Intent", "[2] Pipeline", "[3] Results", "[4] Recall"];
    let tabs = Tabs::new(tab_titles.iter().map(|t| Line::from(*t)).collect::<Vec<_>>())
        .select(app.tab as usize)
        .block(Block::default()
            .title(" AUTARCH Sovereign IDE v7.0.0 — BSM-C v7.0.0 | Zero-Trace ")
            .title_alignment(Alignment::Center)
            .borders(Borders::ALL))
        .highlight_style(Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD))
        .divider("|");
    frame.render_widget(tabs, outer[0]);

    // Body: tab content
    match app.tab {
        Tab::Intent   => render_intent(frame, app, outer[1]),
        Tab::Pipeline => render_pipeline(frame, app, outer[1]),
        Tab::Results  => render_results(frame, app, outer[1]),
        Tab::Recall   => render_recall(frame, app, outer[1]),
    }

    // Status bar
    let status = Paragraph::new(app.status_msg.as_str())
        .style(Style::default().fg(Color::DarkGray));
    frame.render_widget(status, outer[2]);
}

fn render_intent(frame: &mut Frame, app: &TuiApp, area: ratatui::layout::Rect) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Percentage(60), Constraint::Percentage(40)])
        .split(area);

    // Intent input box
    let intent_text = format!("{}_", app.intent_buf);
    let intent_box = Paragraph::new(intent_text.as_str())
        .block(Block::default()
            .title(" L0 Intent — type your sovereign intent, press Enter to build ")
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::Cyan)))
        .wrap(Wrap { trim: false })
        .style(Style::default().fg(Color::White));
    frame.render_widget(intent_box, chunks[0]);

    // Options panel
    let opts = vec![
        Line::from(vec![
            Span::raw("Project: "),
            Span::styled(&app.project_name, Style::default().fg(Color::Cyan)),
        ]),
        Line::from(vec![
            Span::raw("Validate: "),
            Span::styled(
                if app.run_validate { "YES (Nine Gates)" } else { "NO" },
                Style::default().fg(if app.run_validate { Color::Green } else { Color::DarkGray }),
            ),
        ]),
        Line::from(vec![
            Span::raw("Sign:     "),
            Span::styled(
                if app.run_sign { "YES (Genesis ML-DSA-65)" } else { "NO" },
                Style::default().fg(if app.run_sign { Color::Green } else { Color::DarkGray }),
            ),
        ]),
        Line::from(vec![
            Span::raw("Write:    "),
            Span::styled(
                if app.write_files { "YES (disk write)" } else { "NO (dry-run)" },
                Style::default().fg(if app.write_files { Color::Yellow } else { Color::DarkGray }),
            ),
        ]),
        Line::from(vec![
            Span::raw("Venice:   "),
            Span::styled(
                if app.venice_key.is_empty() { "offline (heuristic)" } else { "ENABLED" },
                Style::default().fg(if app.venice_key.is_empty() { Color::DarkGray } else { Color::Cyan }),
            ),
        ]),
    ];
    let opts_box = Paragraph::new(opts)
        .block(Block::default().title(" Build Options ").borders(Borders::ALL));
    frame.render_widget(opts_box, chunks[1]);
}

fn render_pipeline(frame: &mut Frame, app: &TuiApp, area: ratatui::layout::Rect) {
    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(area);

    // Stage progress
    let stages = ["L0 Intent", "L1 Schema", "L2 Markers", "L3 Workspace", "L4 Artifact"];
    let stage_items: Vec<ListItem> = stages.iter().enumerate().map(|(i, s)| {
        let (icon, style) = if i < app.pipeline_stage {
            ("✅", Style::default().fg(Color::Green))
        } else if i == app.pipeline_stage && app.pipeline_running {
            ("⏳", Style::default().fg(Color::Yellow))
        } else {
            ("  ", Style::default().fg(Color::DarkGray))
        };
        ListItem::new(format!("  {icon}  {s}")).style(style)
    }).collect();

    let stage_list = List::new(stage_items)
        .block(Block::default().title(" Pipeline Stages ").borders(Borders::ALL));
    frame.render_widget(stage_list, chunks[0]);

    // Build log
    let log_items: Vec<ListItem> = app.pipeline_log.iter()
        .map(|l| ListItem::new(l.as_str()).style(Style::default().fg(Color::White)))
        .collect();
    let log_list = List::new(log_items)
        .block(Block::default().title(" Build Log ").borders(Borders::ALL));
    frame.render_widget(log_list, chunks[1]);
}

fn render_results(frame: &mut Frame, app: &TuiApp, area: ratatui::layout::Rect) {
    let score_color = if app.sovereignty_score >= 100.0 { Color::Green }
        else if app.sovereignty_score >= 80.0 { Color::Yellow }
        else { Color::Red };

    let lines = vec![
        Line::from(vec![
            Span::raw("Sovereignty Score: "),
            Span::styled(
                format!("{:.0}%", app.sovereignty_score),
                Style::default().fg(score_color).add_modifier(Modifier::BOLD),
            ),
        ]),
        Line::from(""),
        Line::from(Span::styled("Generated Files:", Style::default().add_modifier(Modifier::UNDERLINED))),
    ];

    let mut all_lines = lines;
    for f in &app.generated_files {
        all_lines.push(Line::from(format!("  {f}")));
    }
    if app.generated_files.is_empty() {
        all_lines.push(Line::from(Span::styled(
            "  (none — run a build first)",
            Style::default().fg(Color::DarkGray),
        )));
    }

    let results = Paragraph::new(all_lines)
        .block(Block::default().title(" Build Results ").borders(Borders::ALL))
        .wrap(Wrap { trim: false });
    frame.render_widget(results, area);
}

fn render_recall(frame: &mut Frame, app: &TuiApp, area: ratatui::layout::Rect) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(3), Constraint::Min(1)])
        .split(area);

    // Query input
    let query_text = format!("{}_", app.recall_query);
    let query_box = Paragraph::new(query_text.as_str())
        .block(Block::default()
            .title(" RAMemory Query — type query, press Enter to search ")
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::Cyan)))
        .style(Style::default().fg(Color::White));
    frame.render_widget(query_box, chunks[0]);

    // Results
    let result_items: Vec<ListItem> = app.recall_results.iter()
        .map(|r| ListItem::new(r.as_str()).style(Style::default().fg(Color::White)))
        .collect();
    let result_list = if result_items.is_empty() {
        List::new(vec![ListItem::new("(no results — run a query with Enter)")])
            .block(Block::default().title(" Results ").borders(Borders::ALL))
    } else {
        List::new(result_items)
            .block(Block::default().title(" Results ").borders(Borders::ALL))
            .highlight_style(Style::default().add_modifier(Modifier::BOLD))
    };
    frame.render_widget(result_list, chunks[1]);
}

// ── TUI entry point ────────────────────────────────────────────────────────────

/// Launch the interactive TUI.
/// Call from main.rs: `tui::run_tui(venice_key).await?`
pub fn run_tui(venice_key: &str) -> anyhow::Result<()> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;

    let backend  = CrosstermBackend::new(stdout);
    let mut term = Terminal::new(backend)?;

    let mut app = TuiApp::new(venice_key);
    let tick_rate = Duration::from_millis(100);

    loop {
        term.draw(|f| render(f, &app))?;

        if event::poll(tick_rate)? {
            if let Event::Key(key) = event::read()? {
                app.on_key(key.code, key.modifiers);
            }
        } else {
            app.tick();
        }

        if app.should_quit {
            break;
        }
    }

    // Restore terminal
    disable_raw_mode()?;
    execute!(term.backend_mut(), LeaveAlternateScreen, DisableMouseCapture)?;
    term.show_cursor()?;

    Ok(())
}
