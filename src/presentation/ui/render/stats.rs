use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Flex, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Paragraph, Wrap},
};

use crate::presentation::ui::app::App;
use crate::usecase::history_stats::{HistoryStats, MistakeCount};

use super::common::centered_rect;

const BAR_GLYPH: char = '■';
const KPI_HEIGHT: u16 = 5;
const MIN_TREND_HEIGHT: u16 = 3;
const TREND_HEIGHT: u16 = 11;
const MISSES_HEIGHT: u16 = 7;
const STATUS_HEIGHT: u16 = 2;
const RESET_LABEL: &str = " リセットする ";
const RESET_WIDTH: u16 = 14;
const CONFIRMATION_WIDTH: u16 = 28;
const CONFIRMATION_HEIGHT: u16 = 5;

pub(crate) enum StatsButtons {
    Reset(Rect),
    Confirm { yes: Rect, no: Rect },
}

pub(super) fn render_stats(frame: &mut Frame, app: &App) -> Option<Rect> {
    let stats = app.history_stats();
    let fixed_height = KPI_HEIGHT + MISSES_HEIGHT + STATUS_HEIGHT + 1;
    let area = render_stats_dialog(frame, fixed_height + TREND_HEIGHT + 2);
    let trend_height = area
        .height
        .saturating_sub(fixed_height)
        .clamp(MIN_TREND_HEIGHT, TREND_HEIGHT);
    let [kpi_area, trend_area, misses_area, status_area, footer_area] = Layout::vertical([
        Constraint::Length(KPI_HEIGHT),
        Constraint::Length(trend_height),
        Constraint::Fill(1),
        Constraint::Length(STATUS_HEIGHT),
        Constraint::Length(1),
    ])
    .areas(area);

    frame.render_widget(Paragraph::new(kpi_lines(&stats)), kpi_area);
    frame.render_widget(
        Paragraph::new(recent_wpm_lines(&stats, trend_area)),
        trend_area,
    );
    frame.render_widget(Paragraph::new(miss_lines(&stats)), misses_area);
    if let Some(status) = app.status_message() {
        frame.render_widget(
            Paragraph::new(status)
                .style(Style::default().fg(Color::Yellow))
                .wrap(Wrap { trim: true }),
            status_area,
        );
    }

    let can_reset = footer_area.width >= RESET_WIDTH
        && footer_area.height == 1
        && frame.area().width >= CONFIRMATION_WIDTH
        && frame.area().height >= CONFIRMATION_HEIGHT;
    let button_width = if can_reset { RESET_WIDTH } else { 0 };
    let [hint_area, reset_button] =
        Layout::horizontal([Constraint::Fill(1), Constraint::Length(button_width)])
            .areas(footer_area);
    frame.render_widget(
        Paragraph::new("Enter / Esc: Back").alignment(Alignment::Center),
        hint_area,
    );
    can_reset.then(|| {
        render_button(frame, RESET_LABEL, reset_button);
        reset_button
    })
}

fn render_stats_dialog(frame: &mut Frame, height: u16) -> Rect {
    let area = centered_rect(78, 100, frame.area());
    let [area] = Layout::vertical([Constraint::Length(height.min(area.height))])
        .flex(Flex::Center)
        .areas(area);
    let block = Block::default()
        .borders(Borders::ALL)
        .title(" Stats ")
        .border_style(Style::default().fg(Color::Cyan));
    let inner = block.inner(area);
    frame.render_widget(Clear, area);
    frame.render_widget(block, area);
    inner
}

pub(super) fn render_reset_confirmation(frame: &mut Frame) -> Option<StatsButtons> {
    let screen = frame.area();
    if screen.width < CONFIRMATION_WIDTH || screen.height < CONFIRMATION_HEIGHT {
        return None;
    }
    let [area] = Layout::horizontal([Constraint::Length(CONFIRMATION_WIDTH)])
        .flex(Flex::Center)
        .areas(screen);
    let [area] = Layout::vertical([Constraint::Length(CONFIRMATION_HEIGHT)])
        .flex(Flex::Center)
        .areas(area);
    let block = Block::bordered().border_style(Style::default().fg(Color::Red));
    let [message, _, buttons] =
        Layout::vertical([Constraint::Length(1); 3]).areas(block.inner(area));
    let [yes, _, no] = Layout::horizontal([
        Constraint::Length(5),
        Constraint::Length(2),
        Constraint::Length(4),
    ])
    .flex(Flex::Center)
    .areas(buttons);
    frame.render_widget(Clear, area);
    frame.render_widget(block, area);
    frame.render_widget(
        Paragraph::new("本当に削除していいですか？").alignment(Alignment::Center),
        message,
    );
    render_button(frame, " Yes ", yes);
    render_button(frame, " No ", no);
    Some(StatsButtons::Confirm { yes, no })
}

fn render_button(frame: &mut Frame, label: &str, area: Rect) {
    frame.render_widget(
        Paragraph::new(label).style(Style::default().add_modifier(Modifier::REVERSED)),
        area,
    );
}

fn kpi_lines(stats: &HistoryStats) -> Vec<Line<'static>> {
    vec![
        section_title("Performance"),
        Line::from(""),
        Line::from(vec![
            label_span("Best WPM        "),
            label_span("Avg WPM         "),
            label_span("Avg Accuracy    "),
            label_span("Runs"),
        ]),
        Line::from(vec![
            value_span(format!("{:<16}", format_optional(stats.best_wpm))),
            value_span(format!("{:<16}", format_optional(stats.average_wpm))),
            value_span(format!("{:<16}", format_accuracy(stats.average_accuracy))),
            value_span(stats.count.to_string()),
        ]),
        Line::default(),
    ]
}

fn recent_wpm_lines(stats: &HistoryStats, area: Rect) -> Vec<Line<'static>> {
    let mut lines = vec![section_title("Recent 10 WPM")];
    if stats.count == 0 {
        lines.extend([
            Line::styled(
                "No timed history yet",
                Style::default().fg(Color::Yellow).bold(),
            ),
            Line::from("Finish a timed session to build your stats."),
        ]);
        return lines;
    }
    let visible_count = usize::from(area.height.saturating_sub(1));
    let visible_values = stats
        .recent_wpm
        .iter()
        .skip(stats.recent_wpm.len().saturating_sub(visible_count));
    let labels: Vec<_> = visible_values
        .clone()
        .map(|&wpm| recent_wpm_label(wpm))
        .collect();
    let label_width = labels.iter().map(String::len).max().unwrap_or(0);
    let bar_width = area
        .width
        .saturating_sub(u16::try_from(label_width + 2).unwrap_or(u16::MAX));

    lines.extend(visible_values.zip(labels).map(|(wpm, label)| {
        let squares = (wpm / 10.0).round();
        let bar: String = (1..=bar_width)
            .take_while(|index| f64::from(*index) <= squares)
            .map(|_| BAR_GLYPH)
            .collect();
        Line::from(format!("{label:>label_width$}  {bar}"))
    }));
    lines
}

fn recent_wpm_label(wpm: f64) -> String {
    let whole_wpm = wpm.round_ties_even();
    if (whole_wpm / 10.0).round() > (wpm / 10.0).round() {
        // Keep the fraction when rounding would put the label on the next bar threshold.
        wpm.to_string()
    } else if whole_wpm.abs() >= 1_000_000.0 {
        format!("{whole_wpm:e}")
    } else {
        format!("{whole_wpm:.0}")
    }
}

fn miss_lines(stats: &HistoryStats) -> Vec<Line<'static>> {
    let mut lines = vec![Line::default(), section_title("Frequent Misses")];
    if stats.frequent_mistakes.is_empty() {
        lines.push(Line::from("-"));
        return lines;
    }

    let max_count = stats
        .frequent_mistakes
        .iter()
        .map(|mistake| mistake.count)
        .max()
        .unwrap_or(1);

    lines.extend(
        stats
            .frequent_mistakes
            .iter()
            .map(|mistake| Line::from(format_mistake_bar(mistake, max_count))),
    );
    lines
}

fn section_title(title: &'static str) -> Line<'static> {
    Line::from(Span::styled(
        title,
        Style::default()
            .fg(Color::Cyan)
            .add_modifier(Modifier::BOLD),
    ))
}

fn label_span(label: &'static str) -> Span<'static> {
    Span::styled(label, Style::default().fg(Color::DarkGray))
}

fn value_span(value: String) -> Span<'static> {
    Span::styled(
        value,
        Style::default()
            .fg(Color::Green)
            .add_modifier(Modifier::BOLD),
    )
}

fn format_optional(value: Option<f64>) -> String {
    value.map_or_else(|| "-".into(), |value| format!("{value:.1}"))
}

fn format_accuracy(value: Option<f64>) -> String {
    value.map_or_else(|| "-".into(), |value| format!("{value:.1}%"))
}

fn format_mistake_bar(mistake: &MistakeCount, max_count: usize) -> String {
    const BAR_WIDTH: usize = 24;

    let width = ((mistake.count * BAR_WIDTH).div_ceil(max_count)).max(1);
    format!(
        "{} {:>3}  {}",
        mistake.character,
        mistake.count,
        BAR_GLYPH.to_string().repeat(width)
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::config::AppConfig;
    use crate::domain::history::{HistoryEntry, HistoryMode};
    use ratatui::{Terminal, backend::TestBackend, buffer::Buffer, layout::Position};
    use std::convert::Infallible;

    fn value_from_infallible<T>(result: Result<T, Infallible>) -> T {
        match result {
            Ok(value) => value,
            Err(err) => match err {},
        }
    }

    fn render_to_buffer(app: &App) -> (Buffer, Option<StatsButtons>) {
        let backend = TestBackend::new(100, 30);
        let mut terminal = value_from_infallible(Terminal::new(backend));
        let mut buttons = None;
        value_from_infallible(terminal.draw(|frame| buttons = super::super::render(frame, app)));
        (terminal.backend().buffer().clone(), buttons)
    }

    fn buffer_text(buffer: &Buffer) -> String {
        buffer
            .content()
            .chunks(100)
            .map(|row| {
                row.iter()
                    .map(ratatui::buffer::Cell::symbol)
                    .collect::<String>()
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    #[test]
    fn stats_render_includes_empty_history_and_return_hint() {
        let mut app = App::new(AppConfig::default());
        app.open_stats();
        let (buffer, buttons) = render_to_buffer(&app);
        let text = buffer_text(&buffer);

        assert!(text.contains("┌ Stats ─"));
        assert!(text.contains('┘'));
        assert!(text.contains("No timed history yet"));
        assert!(text.contains("Finish a timed session to build your stats."));
        assert!(text.contains("Enter / Esc: Back"));
        assert!(matches!(buttons, Some(StatsButtons::Reset(button)) if
            button.width == RESET_WIDTH &&
            buffer.cell((button.x, button.y))
                .is_some_and(|cell| cell.modifier.contains(Modifier::REVERSED))));
        assert!(text.contains(" リ セ ッ ト す る  │"));

        for count in [1, 10] {
            app.set_history_entries(vec![history_entry(42.0, 100.0, vec!['a']); count]);
            let (populated, _) = render_to_buffer(&app);
            for title in [
                "Performance",
                "Best WPM",
                "Avg WPM",
                "Avg Accuracy",
                "Runs",
                "Recent 10 WPM",
                "Frequent Misses",
            ] {
                let cells = buffer.content().windows(title.len()).position(|cells| {
                    cells
                        .iter()
                        .map(|cell| cell.symbol().as_bytes())
                        .eq(title.as_bytes().iter().map(std::slice::from_ref))
                });
                assert!(cells.is_some(), "{title}");
                if let Some(start) = cells {
                    let range = start..start + title.len();
                    assert_eq!(
                        buffer.content().get(range.clone()),
                        populated.content().get(range)
                    );
                }
            }
        }
    }

    #[test]
    fn short_stats_dialog_keeps_the_empty_history_message_and_headings() {
        let mut app = App::new(AppConfig::default());
        app.open_stats();
        let backend = TestBackend::new(80, 16);
        let mut terminal = value_from_infallible(Terminal::new(backend));
        value_from_infallible(terminal.draw(|frame| {
            super::super::render(frame, &app);
        }));

        let text: String = terminal
            .backend()
            .buffer()
            .content()
            .iter()
            .map(ratatui::buffer::Cell::symbol)
            .collect();
        assert!(text.contains("No timed history yet"));
        assert!(text.contains("Finish a timed session to build your stats."));
        assert!(text.contains("Recent 10 WPM"));
        assert!(text.contains("Frequent Misses"));
    }

    #[test]
    fn stats_confirmation_shows_the_message_blank_line_and_buttons() {
        let mut app = App::new(AppConfig::default());
        app.open_stats();
        app.confirm_stats_reset();
        let (buffer, buttons) = render_to_buffer(&app);
        assert!(matches!(buttons, Some(StatsButtons::Confirm { .. })));
        let Some(StatsButtons::Confirm { yes, no }) = buttons else {
            return;
        };
        let upper_left = Position::new((100 - CONFIRMATION_WIDTH) / 2, yes.y - 3);
        assert_eq!(
            buffer.cell(upper_left).map(|cell| cell.fg),
            Some(Color::Red)
        );
        assert!(buffer_text(&buffer).contains("本 当 に 削 除 し て い い で す か ？"));
        assert_eq!(
            buffer
                .cell((upper_left.x + 1, yes.y - 2))
                .map(|cell| cell.fg),
            Some(Color::Reset)
        );
        assert!(
            (upper_left.x + 1..upper_left.x + CONFIRMATION_WIDTH - 1).all(|x| buffer
                .cell((x, yes.y - 1))
                .is_some_and(|cell| cell.symbol() == " "))
        );
        for button in [yes, no] {
            assert!((button.x..button.right()).all(|x| {
                buffer
                    .cell((x, button.y))
                    .is_some_and(|cell| cell.modifier.contains(Modifier::REVERSED))
            }));
        }
        assert!(buffer_text(&buffer).contains(" Yes    No "));
    }

    #[test]
    fn stats_render_includes_dashboard_sections() {
        let mut app = App::new(AppConfig::default());
        app.set_history_entries(vec![
            history_entry(999.0, 100.0, vec![]),
            history_entry(4.0, 100.0, vec![]),
            history_entry(5.0, 100.0, vec![]),
            history_entry(10.0, 100.0, vec![]),
            history_entry(14.99, 100.0, vec![]),
            history_entry(15.0, 100.0, vec![]),
            history_entry(21.0, 100.0, vec![]),
            history_entry(25.0, 100.0, vec![]),
            history_entry(40.0, 90.0, vec!['e'; 24]),
            history_entry(60.0, 95.0, vec!['t'; 12]),
            history_entry(72.0, 100.0, vec!['a']),
        ]);

        app.open_stats();
        let (buffer, _) = render_to_buffer(&app);
        let text = buffer_text(&buffer);

        assert!(text.contains("Performance"));
        assert!(text.contains("Best WPM"));
        assert!(text.contains("Avg WPM"));
        assert!(text.contains("Avg Accuracy"));
        assert!(text.contains("Runs"));
        assert!(text.contains("┌ Stats ─"));
        assert!(text.contains('┘'));
        let mut trend = text
            .lines()
            .skip_while(|row| !row.contains("Recent 10 WPM"))
            .map(|row| row.split('│').nth(1).unwrap_or_default());
        let heading = trend.next().unwrap_or_default();
        assert_eq!(heading.trim(), "Recent 10 WPM");
        let margin = heading.len() - heading.trim_start().len();
        let rows: Vec<_> = trend
            .take(10)
            .map(|row| row.split_at(margin).1.trim_end())
            .collect();
        assert_eq!(
            rows,
            [
                "    4",
                "    5  ■",
                "   10  ■",
                "14.99  ■",
                "   15  ■■",
                "   21  ■■",
                "   25  ■■■",
                "   40  ■■■■",
                "   60  ■■■■■■",
                "   72  ■■■■■■■",
            ]
        );
        assert!(text.contains("Frequent Misses"));
        assert!(text.contains("e  24  ■■■■■■■■■■■■■■■■■■■■■■■■ "));
        assert!(text.contains("t  12  ■■■■■■■■■■■■ "));
        assert!(text.contains("a   1  ■ "));
        assert!(text.contains("Enter / Esc: Back"));
    }

    fn history_entry(wpm: f64, accuracy: f64, missed_chars: Vec<char>) -> HistoryEntry {
        HistoryEntry {
            wpm,
            accuracy,
            miss_count: missed_chars.len(),
            elapsed_seconds: 60,
            generation_source: "Local".into(),
            mode: HistoryMode::Timed,
            missed_chars,
        }
    }
}
