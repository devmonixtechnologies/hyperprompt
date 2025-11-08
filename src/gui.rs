use std::time::Duration;

use anyhow::Result;
use crossterm::{
    cursor::{Hide, Show},
    event::{self, Event, KeyCode},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::CrosstermBackend,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, List, ListItem, Paragraph, Wrap},
    Frame, Terminal,
};

use crate::config::GuiConfig;
use crate::registry::CommandRegistry;
use crate::telemetry::TelemetrySnapshot;

const WELCOME_LINES: &[&str] = &["HyperPrompt", "Ultra-fast. Observable. Extensible."];

pub struct WelcomeGui {
    registry: CommandRegistry,
    accent: Color,
    show_palette: bool,
}

impl WelcomeGui {
    pub fn new(registry: CommandRegistry, gui_config: &GuiConfig) -> Self {
        let accent = gui_config
            .accent
            .as_deref()
            .and_then(parse_color)
            .unwrap_or(Color::Cyan);

        Self {
            registry,
            accent,
            show_palette: false,
        }
    }

    pub fn run(&mut self, telemetry: &TelemetrySnapshot) -> Result<()> {
        let mut terminal = setup_terminal()?;

        loop {
            terminal.draw(|frame| self.render(frame, telemetry))?;

            if event::poll(Duration::from_millis(150))? {
                match event::read()? {
                    Event::Key(key) => match key.code {
                        KeyCode::Esc | KeyCode::Char('q') => break,
                        KeyCode::Char('p') => self.show_palette = !self.show_palette,
                        KeyCode::Enter => break,
                        _ => {}
                    },
                    Event::Resize(_, _) => {}
                    _ => {}
                }
            }
        }

        teardown_terminal(&mut terminal)
    }

    fn render(&self, frame: &mut Frame<'_>, telemetry: &TelemetrySnapshot) {
        let size = frame.size();
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Percentage(45),
                Constraint::Min(3),
                Constraint::Length(1),
            ])
            .split(size);

        self.render_welcome(frame, chunks[0]);
        self.render_actions(frame, chunks[1]);
        self.render_status(frame, chunks[2], telemetry);

        if self.show_palette {
            let area = centered_rect(60, 60, size);
            self.render_palette(frame, area);
        }
    }

    fn render_welcome(&self, frame: &mut Frame<'_>, area: Rect) {
        let vertical = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Length(4), Constraint::Min(2)])
            .split(area);

        let headline: Vec<Line> = WELCOME_LINES
            .iter()
            .map(|line| {
                Line::from(Span::styled(
                    *line,
                    Style::default()
                        .fg(self.accent)
                        .add_modifier(Modifier::BOLD),
                ))
            })
            .collect();

        let header = Paragraph::new(headline)
            .alignment(Alignment::Center)
            .block(Block::default().borders(Borders::NONE));
        frame.render_widget(header, vertical[0]);

        let tips = Paragraph::new(vec![
            Line::from("🚀 Welcome back, operator!"),
            Line::from("• Press Enter to launch the prompt"),
            Line::from("• Press P to toggle the command palette"),
            Line::from("• Press Q / Esc to exit"),
        ])
        .style(Style::default().fg(Color::White))
        .block(Block::default().title("Quick Tips").borders(Borders::ALL));

        frame.render_widget(tips, vertical[1]);
    }

    fn render_actions(&self, frame: &mut Frame<'_>, area: Rect) {
        let chunks = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([
                Constraint::Percentage(33),
                Constraint::Percentage(33),
                Constraint::Percentage(34),
            ])
            .horizontal_margin(2)
            .split(area);

        let cards = [
            ("Start Session", "Open the interactive prompt"),
            ("Open Config", "Edit HyperPrompt settings"),
            ("Launch Tutorials", "Explore guided walkthroughs"),
        ];

        for (index, chunk) in chunks.iter().enumerate() {
            let (title, desc) = cards[index];
            let block = Block::default()
                .borders(Borders::ALL)
                .title(Span::styled(title, Style::default().fg(self.accent)))
                .title_alignment(Alignment::Center);

            let body = Paragraph::new(desc)
                .alignment(Alignment::Center)
                .block(block)
                .wrap(Wrap { trim: true });

            frame.render_widget(body, *chunk);
        }
    }

    fn render_status(&self, frame: &mut Frame<'_>, area: Rect, telemetry: &TelemetrySnapshot) {
        let status_line = Line::from(vec![
            Span::styled(
                format!("CPU {:.0}%", telemetry.cpu_usage),
                Style::default().fg(self.accent),
            ),
            Span::raw("  |  "),
            Span::styled(
                format!(
                    "MEM {:.1}/{:.1} MiB",
                    kib_to_mib(telemetry.memory_used_kib),
                    kib_to_mib(telemetry.memory_total_kib)
                ),
                Style::default().fg(Color::Green),
            ),
            Span::raw("  |  Hint: Press P for palette"),
        ]);

        let footer = Paragraph::new(status_line)
            .alignment(Alignment::Center)
            .block(Block::default().borders(Borders::TOP));

        frame.render_widget(footer, area);
    }

    fn render_palette(&self, frame: &mut Frame<'_>, area: Rect) {
        let commands = self.registry.completions();
        let items: Vec<ListItem> = commands
            .iter()
            .take(50)
            .map(|cmd| ListItem::new(Span::styled(cmd, Style::default().fg(Color::White))))
            .collect();

        let list = List::new(items)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .title("Command Palette")
                    .border_style(Style::default().fg(self.accent)),
            )
            .highlight_style(Style::default().bg(self.accent).fg(Color::Black));

        frame.render_widget(Clear, area);
        frame.render_widget(list, area);
    }
}

fn setup_terminal() -> Result<Terminal<CrosstermBackend<std::io::Stdout>>> {
    enable_raw_mode()?;
    let mut stdout = std::io::stdout();
    execute!(stdout, EnterAlternateScreen, Hide)?;
    let mut terminal = Terminal::new(CrosstermBackend::new(stdout))?;
    terminal.clear()?;
    Ok(terminal)
}

fn teardown_terminal(terminal: &mut Terminal<CrosstermBackend<std::io::Stdout>>) -> Result<()> {
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen, Show)?;
    terminal.show_cursor()?;
    Ok(())
}

fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints(
            [
                Constraint::Percentage((100 - percent_y) / 2),
                Constraint::Percentage(percent_y),
                Constraint::Percentage((100 - percent_y) / 2),
            ]
            .as_ref(),
        )
        .split(r);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints(
            [
                Constraint::Percentage((100 - percent_x) / 2),
                Constraint::Percentage(percent_x),
                Constraint::Percentage((100 - percent_x) / 2),
            ]
            .as_ref(),
        )
        .split(popup_layout[1])[1]
}

fn kib_to_mib(value: u64) -> f32 {
    (value as f32) / 1024.0
}

fn parse_color(value: &str) -> Option<Color> {
    match value.to_lowercase().as_str() {
        "red" => Some(Color::Red),
        "green" => Some(Color::Green),
        "blue" => Some(Color::Blue),
        "yellow" => Some(Color::Yellow),
        "magenta" => Some(Color::Magenta),
        "cyan" => Some(Color::Cyan),
        "white" => Some(Color::White),
        _ => None,
    }
}
