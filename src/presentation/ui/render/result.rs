use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Flex, Layout, Rect},
    style::{Color, Style},
    text::Line,
    widgets::{Block, Borders, Clear, Paragraph, Wrap},
};

use crate::presentation::ui::app::App;

use super::common::centered_rect;
use super::wpm_graph;

pub fn render_result(frame: &mut Frame, app: &App) {
    if app.is_rhythm_result() {
        render_rhythm_result(frame, app);
        return;
    }

    let area = centered_rect(70, 60, frame.area());
    let elapsed = app.timer().max(1);
    let score = app.result_wpm();
    let accuracy = app.accuracy();
    let [metrics_area, graph_area, footer_area] =
        split_result_area(area, app.status_message().is_some(), 6);
    let lines = vec![
        Line::from(""),
        Line::from(format!("Typed: {}", app.typed_count())),
        Line::from(format!("Misses: {}", app.incorrects())),
        Line::from(format!("Accuracy: {accuracy:.1}%")),
        Line::from(format!("Time: {elapsed} sec")),
        Line::from(format!("WPM: {score:.1}")),
        Line::from(format!("Source: {}", app.generation_source().label())),
        Line::from(""),
    ];
    frame.render_widget(Clear, area);
    frame.render_widget(
        Paragraph::new(lines)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .title(" Result ")
                    .border_style(Style::default().fg(Color::Green)),
            )
            .alignment(Alignment::Center),
        metrics_area,
    );

    wpm_graph::render_wpm_graph(
        frame,
        graph_area,
        app.wpm_history(),
        Block::default()
            .borders(Borders::ALL)
            .title(" Final WPM Trend ")
            .border_style(Style::default().fg(Color::LightYellow)),
    );

    render_footer(frame, footer_area, app);
}

fn render_rhythm_result(frame: &mut Frame, app: &App) {
    let area = centered_rect(70, 45, frame.area());
    let stats = app.rhythm_stats();
    let lines = stats.map_or_else(
        || {
            vec![
                Line::from("Rhythm Finished"),
                Line::from(""),
                Line::from("Typed: 0"),
                Line::from("Correct: 0"),
                Line::from("Hit: 0"),
                Line::from("OK: 0"),
                Line::from("Misses: 0"),
                Line::from("Accuracy: 0.0%"),
            ]
        },
        |stats| {
            vec![
                Line::from("Rhythm Finished"),
                Line::from(""),
                Line::from(format!("Typed: {}", stats.typed)),
                Line::from(format!("Correct: {}", stats.correct)),
                Line::from(format!("Hit: {}", stats.hit)),
                Line::from(format!("OK: {}", stats.ok)),
                Line::from(format!("Misses: {}", stats.miss)),
                Line::from(format!("Accuracy: {:.1}%", stats.accuracy)),
            ]
        },
    );
    let [metrics_area, _, footer_area] = split_result_area(area, app.status_message().is_some(), 0);

    frame.render_widget(Clear, area);
    frame.render_widget(
        Paragraph::new(lines)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .title(" Result ")
                    .border_style(Style::default().fg(Color::Green)),
            )
            .alignment(Alignment::Center),
        metrics_area,
    );
    render_footer(frame, footer_area, app);
}

fn render_footer(frame: &mut Frame, area: Rect, app: &App) {
    let hint = Line::from("Press Enter to return to menu");
    let footer = if let Some(message) = app.status_message() {
        Paragraph::new(vec![Line::from(message), hint]).wrap(Wrap { trim: true })
    } else {
        Paragraph::new(hint)
    };
    frame.render_widget(footer.alignment(Alignment::Center), area);
}

fn split_result_area(area: Rect, show_status: bool, graph_height: u16) -> [Rect; 3] {
    const METRICS_HEIGHT: u16 = 10;

    let footer_height = if show_status {
        area.height.min(3)
    } else {
        u16::from(area.height > METRICS_HEIGHT)
    };
    let metrics_height = area
        .height
        .saturating_sub(footer_height)
        .min(METRICS_HEIGHT);
    let graph_height = if area.height < METRICS_HEIGHT + graph_height + footer_height {
        0
    } else {
        graph_height
    };

    Layout::vertical([
        Constraint::Length(metrics_height),
        Constraint::Length(graph_height),
        Constraint::Length(footer_height),
    ])
    .flex(Flex::Center)
    .areas(area)
}

#[cfg(test)]
mod tests {
    use super::{render_result, split_result_area};
    use crate::domain::config::AppConfig;
    use crate::presentation::ui::app::App;
    use ratatui::{Terminal, backend::TestBackend, buffer::Cell, layout::Rect};

    #[test]
    fn save_error_is_visible_on_a_short_result_screen() {
        let Ok(mut terminal) = Terminal::new(TestBackend::new(80, 16));
        let mut app = App::new(AppConfig::default());
        app.set_status_message("Failed to save history: disk error");
        let Ok(_) = terminal.draw(|frame| render_result(frame, &app));
        let output: String = terminal
            .backend()
            .buffer()
            .content()
            .iter()
            .map(Cell::symbol)
            .collect();
        assert!(output.contains("Failed to save history: disk error"));
    }

    #[test]
    fn split_result_area_reserves_graph_and_footer_when_height_allows() {
        let [metrics_area, graph_area, footer_area] =
            split_result_area(Rect::new(0, 0, 60, 20), false, 6);

        assert_eq!(metrics_area.height, 10);
        assert_eq!(graph_area.height, 6);
        assert_eq!(footer_area.height, 1);
        assert_eq!(graph_area.y, metrics_area.y + metrics_area.height);
        assert_eq!(footer_area.y, graph_area.y + graph_area.height);
    }

    #[test]
    fn standard_result_shows_current_session_and_unframed_hint() {
        let Ok(mut terminal) = Terminal::new(TestBackend::new(80, 40));
        let app = App::new(AppConfig::default());
        let Ok(_) = terminal.draw(|frame| render_result(frame, &app));
        let rows: Vec<String> = terminal
            .backend()
            .buffer()
            .content()
            .as_chunks::<80>()
            .0
            .iter()
            .map(|row| row.iter().map(Cell::symbol).collect())
            .collect();

        assert!(!rows.iter().any(|row| row.contains("Typing Finished")
            || row.contains("History")
            || row.contains("Mode:")));
        assert!(rows.windows(10).any(|rows| matches!(rows,
            [top, before_typed, typed, _, _, _, _, source, after_source, bottom]
            if top.contains("┌ Result ")
                && before_typed.trim().trim_matches('│').trim().is_empty()
                && typed.contains("Typed: 0")
                && source.contains("Source: Local")
                && after_source.trim().trim_matches('│').trim().is_empty()
                && bottom.trim_start().starts_with('└')
        )));
        assert!(rows.iter().any(|row| row.contains("Final WPM Trend")));
        assert!(
            rows.iter()
                .any(|row| row.trim() == "Press Enter to return to menu")
        );
    }

    #[test]
    fn rhythm_result_shows_metrics_without_mode() {
        let Ok(mut terminal) = Terminal::new(TestBackend::new(80, 24));
        let mut app = App::new(AppConfig::default());
        app.prepare_rhythm_game("a");
        app.start_rhythm_typing();
        app.finish_typing();

        let Ok(_) = terminal.draw(|frame| render_result(frame, &app));
        let output: String = terminal
            .backend()
            .buffer()
            .content()
            .iter()
            .map(Cell::symbol)
            .collect();
        assert!(output.contains("Accuracy: 0.0%"));
        assert!(!output.contains("Mode:"));
        assert!(output.contains("Press Enter to return to menu"));
    }

    #[test]
    fn split_result_area_hides_graph_when_height_is_small() {
        let [metrics_area, graph_area, footer_area] =
            split_result_area(Rect::new(0, 0, 60, 10), false, 6);

        assert_eq!(metrics_area.height, 10);
        assert_eq!(graph_area.height, 0);
        assert_eq!(footer_area.height, 0);
    }
}
