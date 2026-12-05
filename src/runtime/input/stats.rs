use crossterm::event::{KeyCode, KeyEvent};
use ratatui::layout::Position;

use crate::config;
use crate::presentation::ui::app::{App, AppState};
use crate::presentation::ui::render::StatsButtons;

pub(super) fn handle_stats_input(key: KeyEvent, app: &mut App) {
    match (app.state(), key.code) {
        (AppState::Stats, KeyCode::Enter | KeyCode::Esc) => app.return_to_menu(),
        (AppState::StatsResetConfirmation, KeyCode::Esc) => app.open_stats(),
        _ => {}
    }
}

pub(super) fn handle_stats_click(position: Position, app: &mut App, buttons: StatsButtons) {
    match (app.state(), buttons) {
        (AppState::Stats, StatsButtons::Reset(button)) if button.contains(position) => {
            app.confirm_stats_reset();
        }
        (AppState::StatsResetConfirmation, StatsButtons::Confirm { no, .. })
            if no.contains(position) =>
        {
            app.open_stats();
        }
        (AppState::StatsResetConfirmation, StatsButtons::Confirm { yes, .. })
            if yes.contains(position) =>
        {
            app.open_stats();
            match config::reset_history() {
                Ok(()) => app.set_history_entries(Vec::new()),
                Err(err) => app.set_status_message(format!("Failed to reset history: {err}")),
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::config::AppConfig;
    use crate::presentation::ui::app::MenuItem;
    use crossterm::event::{KeyEventKind, KeyEventState, KeyModifiers};

    fn key(code: KeyCode) -> KeyEvent {
        KeyEvent {
            code,
            modifiers: KeyModifiers::empty(),
            kind: KeyEventKind::Press,
            state: KeyEventState::empty(),
        }
    }

    fn stats_app() -> App {
        let mut app = App::new(AppConfig::default());
        app.move_menu_up();
        app.move_menu_up();
        assert_eq!(app.menu_selected(), MenuItem::Stats);
        app.open_stats();
        app
    }

    #[test]
    fn enter_returns_from_stats_to_menu() {
        let mut app = stats_app();

        handle_stats_input(key(KeyCode::Enter), &mut app);

        assert_eq!(app.state(), AppState::Menu);
        assert_eq!(app.menu_selected(), MenuItem::Stats);
    }

    #[test]
    fn escape_returns_from_stats_to_menu() {
        let mut app = stats_app();

        handle_stats_input(key(KeyCode::Esc), &mut app);

        assert_eq!(app.state(), AppState::Menu);
        assert_eq!(app.menu_selected(), MenuItem::Stats);
    }
}
