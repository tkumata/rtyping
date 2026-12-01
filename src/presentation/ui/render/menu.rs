use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Paragraph, Wrap},
};

use crate::presentation::ui::app::{App, MenuItem};

use super::common::{centered_rect, render_help_overlay};

const MENU_HEIGHT: u16 = 8;
const MIN_MENU_WRAP_WIDTH: u16 = 20;

pub fn render_menu(frame: &mut Frame, app: &App) {
    let area = frame.area();
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage(20),
            Constraint::Length(11),
            Constraint::Length(MENU_HEIGHT),
            Constraint::Length(3),
            Constraint::Min(0),
        ])
        .split(area);
    let [_, title_area, menu_area, hint_area, _] = &*chunks else {
        return;
    };

    let title_text = logo_lines();

    let title = Paragraph::new(title_text)
        .block(
            Block::default()
                .borders(Borders::NONE)
                .border_style(Style::default().fg(Color::Cyan)),
        )
        .alignment(Alignment::Center);
    frame.render_widget(title, *title_area);

    let menu_lines = app
        .visible_menu_items()
        .into_iter()
        .map(|item| menu_line(app, item, menu_label(item)))
        .collect::<Vec<_>>();
    let menu = Paragraph::new(menu_lines)
        .block(
            Block::default()
                .borders(Borders::NONE)
                .border_style(Style::default().fg(Color::Blue)),
        )
        .alignment(Alignment::Center);
    // Use one row per entry if the long labels cannot wrap to at most two rows each.
    let menu = if menu_area.width >= MIN_MENU_WRAP_WIDTH && menu_area.height >= MENU_HEIGHT {
        menu.wrap(Wrap { trim: false })
    } else {
        menu
    };
    frame.render_widget(menu, *menu_area);

    let hint = Paragraph::new(vec![Line::from(vec![
        Span::styled("Up/Down", Style::default().fg(Color::Yellow)),
        Span::raw(" to select, "),
        Span::styled("Enter", Style::default().fg(Color::Yellow)),
        Span::raw(" to confirm, "),
        Span::styled("h", Style::default().fg(Color::Yellow)),
        Span::raw(" for help"),
    ])])
    .alignment(Alignment::Center);
    frame.render_widget(hint, *hint_area);

    if let Some(message) = app.status_message() {
        let message_area = centered_rect(70, 15, area);
        frame.render_widget(Clear, message_area);
        frame.render_widget(
            Paragraph::new(message)
                .block(
                    Block::default()
                        .borders(Borders::ALL)
                        .title(" Status ")
                        .border_style(Style::default().fg(Color::Yellow)),
                )
                .wrap(Wrap { trim: true }),
            message_area,
        );
    }

    if app.is_help_visible() {
        render_help_overlay(frame, app.help_scroll());
    }
}

fn menu_line(app: &App, item: MenuItem, label: &str) -> Line<'static> {
    let selected = app.menu_selected() == item;
    let pointer = if selected { "▶︎" } else { " " };
    let style = if selected {
        Style::default()
            .fg(Color::Yellow)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(Color::White)
    };
    Line::from(vec![
        Span::styled(format!("{pointer} "), style),
        Span::styled(label.to_string(), style),
    ])
}

fn menu_label(item: MenuItem) -> &'static str {
    match item {
        MenuItem::StartGame => "Play with Local Generation",
        MenuItem::PracticeMode => "Practice Mode",
        MenuItem::StartGameRhythm => "Rhythm Mode",
        MenuItem::StartGameGroq => "Play with GroqCloud Generation",
        MenuItem::Stats => "Stats",
        MenuItem::Config => "Config",
    }
}

fn logo_lines() -> Vec<Line<'static>> {
    const LOGO_COLORS: [Color; 6] = [
        Color::Rgb(198, 229, 255),
        Color::Rgb(214, 236, 255),
        Color::Rgb(228, 242, 255),
        Color::Rgb(239, 247, 255),
        Color::Rgb(247, 251, 255),
        Color::Rgb(255, 255, 255),
    ];

    [
        " ____     _____            _             ",
        "|  _ \\   |_   _|   _ _ __ (_)_ __   __ _ ",
        "| |_) | _  | || | | | '_ \\| | '_ \\ / _` |",
        "|  _ < (_) | || |_| | |_) | | | | | (_| |",
        "|_| \\_\\    |_| \\__, | .__/|_|_| |_|\\__, |",
        "               |___/|_|            |___/ ",
    ]
    .into_iter()
    .zip(LOGO_COLORS)
    .map(|(line, color)| Line::from(Span::styled(line, Style::default().fg(color))))
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::config::AppConfig;
    use ratatui::{Terminal, backend::TestBackend};
    use std::convert::Infallible;

    fn value_from_infallible<T>(result: Result<T, Infallible>) -> T {
        match result {
            Ok(value) => value,
            Err(err) => match err {},
        }
    }

    fn render_to_text(app: &App, width: u16) -> String {
        let backend = TestBackend::new(width, 34);
        let mut terminal = value_from_infallible(Terminal::new(backend));
        value_from_infallible(terminal.draw(|frame| render_menu(frame, app)));

        terminal
            .backend()
            .buffer()
            .content()
            .iter()
            .map(ratatui::buffer::Cell::symbol)
            .collect::<String>()
    }

    #[test]
    fn menu_render_includes_core_entries_and_selected_marker() {
        let app = App::new(AppConfig::default());

        let text = render_to_text(&app, 100);

        assert!(text.contains("▶︎ Play with Local Generation"));
        assert!(text.contains("Practice Mode"));
        assert!(text.contains("Rhythm Mode"));
        assert!(text.contains("Stats"));
        assert!(text.contains("Config"));
        assert!(text.contains("Up/Down"));
        assert!(text.contains("Enter"));
    }

    #[test]
    fn menu_render_shows_only_configured_groq_provider() {
        let mut config = AppConfig::default();
        assert!(
            !render_to_text(&App::new(config.clone()), 100)
                .contains("Play with GroqCloud Generation")
        );
        config.groq.api_url = "https://groq.example".into();
        config.groq.api_key = "test-key".into();
        config.groq.model = "test-model".into();

        let app = App::new(config);
        let text = render_to_text(&app, 100);

        assert!(!text.contains("Start Game via Google AI Studio"));
        assert!(text.contains("Play with GroqCloud Generation"));

        for width in 20..=32 {
            let narrow_text = render_to_text(&app, width);
            assert_eq!(narrow_text.matches("Generation").count(), 2, "{width}");
            assert!(narrow_text.contains("Config"), "{width}");
        }
        assert!(render_to_text(&app, 16).contains("Config"));
    }
}
