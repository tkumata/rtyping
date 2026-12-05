mod common;
mod config_screen;
mod loading;
mod menu;
mod result;
mod rhythm;
mod stats;
mod typing;
mod wpm_graph;

use ratatui::Frame;

use super::app::{App, AppState};

pub(crate) use stats::StatsButtons;

pub fn help_line_count() -> u16 {
    common::help_line_count()
}

pub fn render(frame: &mut Frame, app: &App) -> Option<StatsButtons> {
    match app.state() {
        AppState::Menu => menu::render_menu(frame, app),
        AppState::Config => config_screen::render_config(frame, app),
        AppState::Stats => {
            menu::render_menu(frame, app);
            return stats::render_stats(frame, app).map(StatsButtons::Reset);
        }
        AppState::StatsResetConfirmation => {
            menu::render_menu(frame, app);
            stats::render_stats(frame, app);
            return stats::render_reset_confirmation(frame);
        }
        AppState::Loading => loading::render_loading(frame, app),
        AppState::Typing => typing::render_typing(frame, app),
        AppState::RhythmTyping => rhythm::render_rhythm(frame, app),
        AppState::Result => result::render_result(frame, app),
    }
    None
}
