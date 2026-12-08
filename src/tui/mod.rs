use anyhow::Result;
use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind},
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
    execute,
};
use ratatui::{
    backend::CrosstermBackend,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style, Stylize},
    text::{Line, Span, Text},
    widgets::{Block, Borders, List, ListItem, ListState, Paragraph, Tabs, Wrap},
    Terminal,
};
use std::io;
use std::time::Duration;

use crate::cleaner::{AppScanner, ArtifactFinder, OrphanFinder, Safety, ScanResult, Artifact};

pub fn run_tui() -> Result<()> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let mut app = TuiApp::new()?;
    let res = app.run(&mut terminal);

    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;

    res
}

struct TuiApp {
    scanner: AppScanner,
    finder: ArtifactFinder,
    orphan_finder: OrphanFinder,
    safety: Safety,
    
    tabs: Vec<String>,
    selected_tab: usize,
    
    // Scan tab
    apps: Vec<ScanResult>,
    app_list_state: ListState,
    selected_app_artifacts: Vec<Artifact>,
    artifact_list_state: ListState,
    
    // Orphans tab
    orphans: Vec<crate::cleaner::Orphan>,
    orphan_list_state: ListState,
    
    // Status
    status_message: String,
    is_scanning: bool,
    dry_run: bool,
    use_trash: bool,
}

impl TuiApp {
    fn new() -> Result<Self> {
        let safety = Safety::new(true, true, false, true); // Default to dry-run in TUI
        
        Ok(Self {
            scanner: AppScanner::new(),
            finder: ArtifactFinder::new(),
            orphan_finder: OrphanFinder::new(),
            safety,
            
            tabs: vec!["Scan".to_string(), "Orphans".to_string(), "Settings".to_string()],
            selected_tab: 0,
            
            apps: Vec::new(),
            app_list_state: ListState::default(),
            selected_app_artifacts: Vec::new(),
            artifact_list_state: ListState::default(),
            
            orphans: Vec::new(),
            orphan_list_state: ListState::default(),
            
            status_message: "Press 's' to scan for applications".to_string(),
            is_scanning: false,
            dry_run: true,
            use_trash: true,
        })
    }

    fn run(&mut self, terminal: &mut Terminal<CrosstermBackend<io::Stdout>>) -> Result<()> {
        loop {
            terminal.draw(|f| self.ui(f))?;

            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Press {
                    match key.code {
                        KeyCode::Char('q') => break,
                        KeyCode::Char('s') if self.selected_tab == 0 => self.scan_apps()?,
                        KeyCode::Char('o') if self.selected_tab == 1 => self.scan_orphans()?,
                        KeyCode::Char('u') => self.uninstall_selected()?,
                        KeyCode::Char('d') => self.toggle_dry_run(),
                        KeyCode::Char('t') => self.toggle_trash(),
                        KeyCode::Tab => self.next_tab(),
                        KeyCode::BackTab => self.prev_tab(),
                        KeyCode::Down => self.next_item(),
                        KeyCode::Up => self.prev_item(),
                        KeyCode::Right => self.select_app(),
                        KeyCode::Left => self.deselect_app(),
                        KeyCode::Enter => self.confirm_action()?,
                        _ => {}
                    }
                }
            }
        }
        Ok(())
    }

    fn ui(&mut self, f: &mut ratatui::Frame) {
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(3), // Tabs
                Constraint::Min(0),    // Content
                Constraint::Length(3), // Status bar
            ])
            .split(f.area());

        // Tabs
        let tabs = Tabs::new(self.tabs.iter().map(|t| t.as_str()).collect::<Vec<_>>())
            .block(Block::default().borders(Borders::ALL).title(" Ocean Cleaner "))
            .highlight_style(Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD))
            .select(self.selected_tab);
        f.render_widget(tabs, chunks[0]);

        // Content based on selected tab
        match self.selected_tab {
            0 => self.render_scan_tab(f, chunks[1]),
            1 => self.render_orphans_tab(f, chunks[1]),
            2 => self.render_settings_tab(f, chunks[1]),
            _ => {}
        }

        // Status bar
        let status = Paragraph::new(self.status_message.as_str())
            .style(Style::default().fg(Color::Yellow))
            .block(Block::default().borders(Borders::ALL));
        f.render_widget(status, chunks[2]);
    }

    fn render_scan_tab(&mut self, f: &mut ratatui::Frame, area: Rect) {
        let chunks = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(40), Constraint::Percentage(60)])
            .split(area);

        // App list
        let items: Vec<ListItem> = self.apps.iter().map(|app| {
            ListItem::new(Line::from(vec![
                Span::styled("📦 ", Style::default().fg(Color::Cyan)),
                Span::styled(&app.name, Style::default().add_modifier(Modifier::BOLD)),
                Span::raw(format!(" [{}]", app.source)),
            ]))
        }).collect();

        let app_list = List::new(items)
            .block(Block::default().borders(Borders::ALL).title(" Applications "))
            .highlight_style(Style::default().bg(Color::DarkGray).fg(Color::White).add_modifier(Modifier::BOLD))
            .highlight_symbol("▶ ");
        f.render_stateful_widget(app_list, chunks[0], &mut self.app_list_state);

        // Artifacts for selected app
        if let Some(selected) = self.app_list_state.selected() {
            if selected < self.selected_app_artifacts.len() {
                let items: Vec<ListItem> = self.selected_app_artifacts.iter().map(|artifact| {
                    let icon = if artifact.is_user_data { "👤" } else { "⚙️" };
                    let color = if artifact.is_user_data { Color::Yellow } else { Color::Red };
                    ListItem::new(Line::from(vec![
                        Span::styled(format!("{} ", icon), Style::default()),
                        Span::styled(artifact.path.display().to_string(), Style::default().fg(color)),
                        Span::raw(format!(" ({})", artifact.category)),
                    ]))
                }).collect();

                let artifact_list = List::new(items)
                    .block(Block::default().borders(Borders::ALL).title(" Artifacts to Clean "))
                    .highlight_style(Style::default().bg(Color::DarkGray).fg(Color::White).add_modifier(Modifier::BOLD));
                f.render_stateful_widget(artifact_list, chunks[1], &mut self.artifact_list_state);
            } else {
                let msg = Paragraph::new("Select an application to see artifacts")
                    .block(Block::default().borders(Borders::ALL).title(" Artifacts "))
                    .style(Style::default().fg(Color::DarkGray));
                f.render_widget(msg, chunks[1]);
            }
        } else {
            let msg = Paragraph::new("Select an application to see artifacts")
                .block(Block::default().borders(Borders::ALL).title(" Artifacts "))
                .style(Style::default().fg(Color::DarkGray));
            f.render_widget(msg, chunks[1]);
        }
    }

    fn render_orphans_tab(&mut self, f: &mut ratatui::Frame, area: Rect) {
        let items: Vec<ListItem> = self.orphans.iter().map(|orphan| {
            let icon = match orphan.kind {
                crate::cleaner::OrphanKind::EmptyDir => "📁",
                crate::cleaner::OrphanKind::BrokenSymlink => "🔗",
                crate::cleaner::OrphanKind::DuplicateFile => "📄",
                crate::cleaner::OrphanKind::OrphanConfig => "⚙️",
                crate::cleaner::OrphanKind::OrphanCache => "🗑️",
                crate::cleaner::OrphanKind::OrphanLog => "📝",
                crate::cleaner::OrphanKind::OrphanData => "📦",
            };
            ListItem::new(Line::from(vec![
                Span::styled(format!("{} ", icon), Style::default()),
                Span::styled(orphan.path.display().to_string(), Style::default().fg(Color::Red)),
                Span::raw(format!(" ({}) ", orphan.kind)),
                Span::styled(format!("({})", crate::format_size(orphan.size)), Style::default().fg(Color::DarkGray)),
            ]))
        }).collect();

        let list = List::new(items)
            .block(Block::default().borders(Borders::ALL).title(" Orphaned Items "))
            .highlight_style(Style::default().bg(Color::DarkGray).fg(Color::White).add_modifier(Modifier::BOLD));
        f.render_stateful_widget(list, area, &mut self.orphan_list_state);
    }

    fn render_settings_tab(&mut self, f: &mut ratatui::Frame, area: Rect) {
        let text = Text::from(vec![
            Line::from(""),
            Line::from(vec![
                Span::styled("Dry Run: ", Style::default().add_modifier(Modifier::BOLD)),
                Span::styled(if self.dry_run { "ON (safe)" } else { "OFF (will delete)" }, 
                    Style::default().fg(if self.dry_run { Color::Green } else { Color::Red })),
            ]),
            Line::from(""),
            Line::from(vec![
                Span::styled("Use Trash: ", Style::default().add_modifier(Modifier::BOLD)),
                Span::styled(if self.use_trash { "ON" } else { "OFF (permanent delete)" },
                    Style::default().fg(if self.use_trash { Color::Green } else { Color::Red })),
            ]),
            Line::from(""),
            Line::from("Press 'd' to toggle Dry Run"),
            Line::from("Press 't' to toggle Trash"),
            Line::from(""),
            Line::from("Keyboard Shortcuts:"),
            Line::from("  Tab/Shift+Tab - Switch tabs"),
            Line::from("  ↑/↓ - Navigate"),
            Line::from("  → - Select app / view artifacts"),
            Line::from("  ← - Back to app list"),
            Line::from("  s - Scan apps (Scan tab)"),
            Line::from("  o - Scan orphans (Orphans tab)"),
            Line::from("  u - Uninstall selected"),
            Line::from("  Enter - Confirm action"),
            Line::from("  q - Quit"),
        ]);

        let paragraph = Paragraph::new(text)
            .block(Block::default().borders(Borders::ALL).title(" Settings "))
            .wrap(Wrap { trim: true });
        f.render_widget(paragraph, area);
    }

    fn scan_apps(&mut self) -> Result<()> {
        self.status_message = "Scanning for applications...".to_string();
        self.is_scanning = true;
        self.apps = self.scanner.scan_all()?;
        self.app_list_state.select(Some(0));
        self.status_message = format!("Found {} applications. Press → to view artifacts.", self.apps.len());
        self.is_scanning = false;
        Ok(())
    }

    fn scan_orphans(&mut self) -> Result<()> {
        self.status_message = "Scanning for orphans...".to_string();
        self.orphans = self.orphan_finder.find(true, true, false)?;
        self.orphan_list_state.select(Some(0));
        self.status_message = format!("Found {} orphaned items.", self.orphans.len());
        Ok(())
    }

    fn select_app(&mut self) {
        if let Some(selected) = self.app_list_state.selected() {
            if selected < self.apps.len() {
                let app = &self.apps[selected];
                match self.finder.find_artifacts(app) {
                    Ok(artifacts) => {
                        self.selected_app_artifacts = artifacts;
                        self.artifact_list_state.select(Some(0));
                        self.status_message = format!("Found {} artifacts for {}", self.selected_app_artifacts.len(), app.name);
                    }
                    Err(e) => self.status_message = format!("Error: {}", e),
                }
            }
        }
    }

    fn deselect_app(&mut self) {
        self.selected_app_artifacts.clear();
        self.artifact_list_state.select(None);
    }

    fn next_item(&mut self) {
        match self.selected_tab {
            0 => {
                if self.selected_app_artifacts.is_empty() {
                    let i = self.app_list_state.selected().unwrap_or(0);
                    if i + 1 < self.apps.len() {
                        self.app_list_state.select(Some(i + 1));
                    }
                } else {
                    let i = self.artifact_list_state.selected().unwrap_or(0);
                    if i + 1 < self.selected_app_artifacts.len() {
                        self.artifact_list_state.select(Some(i + 1));
                    }
                }
            }
            1 => {
                let i = self.orphan_list_state.selected().unwrap_or(0);
                if i + 1 < self.orphans.len() {
                    self.orphan_list_state.select(Some(i + 1));
                }
            }
            _ => {}
        }
    }

    fn prev_item(&mut self) {
        match self.selected_tab {
            0 => {
                if self.selected_app_artifacts.is_empty() {
                    let i = self.app_list_state.selected().unwrap_or(0);
                    if i > 0 {
                        self.app_list_state.select(Some(i - 1));
                    }
                } else {
                    let i = self.artifact_list_state.selected().unwrap_or(0);
                    if i > 0 {
                        self.artifact_list_state.select(Some(i - 1));
                    }
                }
            }
            1 => {
                let i = self.orphan_list_state.selected().unwrap_or(0);
                if i > 0 {
                    self.orphan_list_state.select(Some(i - 1));
                }
            }
            _ => {}
        }
    }

    fn next_tab(&mut self) {
        self.selected_tab = (self.selected_tab + 1) % self.tabs.len();
    }

    fn prev_tab(&mut self) {
        self.selected_tab = if self.selected_tab == 0 { self.tabs.len() - 1 } else { self.selected_tab - 1 };
    }

    fn toggle_dry_run(&mut self) {
        self.dry_run = !self.dry_run;
        self.safety.dry_run = self.dry_run;
        self.status_message = format!("Dry run: {}", if self.dry_run { "ON" } else { "OFF" });
    }

    fn toggle_trash(&mut self) {
        self.use_trash = !self.use_trash;
        self.safety.use_trash = self.use_trash;
        self.status_message = format!("Trash: {}", if self.use_trash { "ON" } else { "OFF" });
    }

    fn uninstall_selected(&mut self) -> Result<()> {
        if self.selected_app_artifacts.is_empty() {
            self.status_message = "No artifacts selected".to_string();
            return Ok(());
        }

        if self.dry_run {
            self.status_message = "Dry run mode - no changes made. Press 'd' to disable.".to_string();
            return Ok(());
        }

        let uninstaller = crate::cleaner::Uninstaller::new(self.safety.clone());
        // Note: In real implementation, we'd need to handle the safety clone differently
        // For now, just show confirmation
        self.status_message = "Uninstall would run here. Implement confirm dialog.".to_string();
        Ok(())
    }

    fn confirm_action(&mut self) -> Result<()> {
        // Placeholder for confirmation dialog
        self.status_message = "Action confirmed (placeholder)".to_string();
        Ok(())
    }
}

impl Clone for Safety {
    fn clone(&self) -> Self {
        Self {
            dry_run: self.dry_run,
            use_trash: self.use_trash,
            force: self.force,
            verbose: self.verbose,
            trash_dir: self.trash_dir.clone(),
            backup_log: self.backup_log.clone(),
            backups: self.backups.clone(),
        }
    }
}