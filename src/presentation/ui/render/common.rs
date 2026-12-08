use std::sync::LazyLock;

use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span, Text},
    widgets::{Block, Borders, Clear, Paragraph, Wrap},
};

const HELP_TEXT: &str = include_str!(concat!(env!("OUT_DIR"), "/help.txt"));
static STYLED_HELP: LazyLock<Text<'static>> = LazyLock::new(|| styled_help(HELP_TEXT));
const DECORATION_BLOCK: &str = "▗ ████████ ▖\n ▚█▙████▟█▞\n  ████████\n   ▛    ▜";

fn styled_help(text: &str) -> Text<'_> {
    let mut style = Style::default();
    Text::from_iter(text.lines().map(|line| {
        let mut parts = line.split("\x1b[");
        let mut spans = vec![Span::styled(parts.next().unwrap_or_default(), style)];
        for (codes, text) in parts.filter_map(|part| part.split_once('m')) {
            for code in codes.split(';') {
                style = match code {
                    "" | "0" => Style::default(),
                    "1" => style.add_modifier(Modifier::BOLD),
                    "3" | "4" => style.add_modifier(Modifier::UNDERLINED),
                    "22" => style.remove_modifier(Modifier::BOLD),
                    "23" | "24" => style.remove_modifier(Modifier::UNDERLINED),
                    _ => style,
                };
            }
            spans.push(Span::styled(text, style));
        }
        Line::from(spans)
    }))
}

fn help_area(area: Rect) -> Rect {
    centered_rect(85, 70, area)
}

fn help_paragraph() -> Paragraph<'static> {
    Paragraph::new(STYLED_HELP.clone()).wrap(Wrap { trim: false })
}

pub fn help_max_scroll(area: Rect) -> u16 {
    help_scroll_limit(&help_paragraph(), help_area(area))
}

fn help_scroll_limit(paragraph: &Paragraph<'_>, area: Rect) -> u16 {
    let width = area.width.saturating_sub(2);
    let height = area.height.saturating_sub(2);
    let overflow = paragraph
        .line_count(width)
        .saturating_sub(usize::from(height));
    u16::try_from(overflow).unwrap_or(u16::MAX)
}

pub fn render_help_overlay(frame: &mut Frame, scroll: u16) {
    let area = help_area(frame.area());
    let paragraph = help_paragraph();
    let scroll = scroll.min(help_scroll_limit(&paragraph, area));
    frame.render_widget(Clear, area);
    frame.render_widget(
        paragraph
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .title(" Help ")
                    .border_style(Style::default().fg(Color::Yellow)),
            )
            .scroll((scroll, 0)),
        area,
    );
}

pub fn render_decoration_block(frame: &mut Frame, area: Rect) {
    let block_height = 4_u16;
    let block_width = 13_u16;

    if area.height >= block_height && area.width >= block_width {
        let x = area.x + area.width.saturating_sub(block_width);
        let y = area.y + area.height.saturating_sub(block_height);
        let block_area = Rect::new(x, y, block_width, block_height);
        let block_lines: Vec<Line> = DECORATION_BLOCK
            .lines()
            .map(|line| Line::from(Span::styled(line, Style::default().fg(Color::DarkGray))))
            .collect();

        frame.render_widget(Paragraph::new(block_lines), block_area);
    }
}

pub fn centered_rect(percent_x: u16, percent_y: u16, area: Rect) -> Rect {
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(area);
    let [_, middle_row, _] = &*popup_layout else {
        return area;
    };

    let inner_layout = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(*middle_row);
    let [_, middle_col, _] = &*inner_layout else {
        return area;
    };

    *middle_col
}

#[cfg(test)]
mod tests {
    use ratatui::{Terminal, backend::TestBackend};

    use super::*;

    #[test]
    fn help_preserves_styles_and_scrolls_to_the_end_in_a_narrow_dialog() {
        let mut terminal = Terminal::new(TestBackend::new(40, 24)).expect("create test terminal");
        terminal
            .draw(|frame| render_help_overlay(frame, 0))
            .expect("draw start of help");
        let start = terminal.backend().buffer();
        for style in [Modifier::BOLD, Modifier::UNDERLINED] {
            assert!(
                start
                    .content()
                    .iter()
                    .any(|cell| cell.modifier.contains(style))
            );
        }

        let area = start.area;
        assert!(help_max_scroll(area) > help_max_scroll(Rect { width: 80, ..area }));
        terminal
            .draw(|frame| render_help_overlay(frame, help_max_scroll(area)))
            .expect("draw end of help");
        let end = terminal.backend().buffer();
        let text: String = end
            .content()
            .iter()
            .map(ratatui::buffer::Cell::symbol)
            .collect();
        assert!(text.contains("WPM ="));
        assert!(text.contains("60)"));
    }
}
