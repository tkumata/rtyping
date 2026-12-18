use super::{App, MenuItem};

#[derive(Clone, Copy)]
enum Direction {
    Previous,
    Next,
}

impl App {
    pub fn visible_menu_items(&self) -> Vec<MenuItem> {
        let mut items = vec![MenuItem::StartGame];
        if self.config.groq.is_ready() {
            items.push(MenuItem::StartGameGroq);
        }
        items.extend([
            MenuItem::StartGameRhythm,
            MenuItem::PracticeMode,
            MenuItem::Stats,
            MenuItem::Config,
        ]);
        items
    }

    pub fn move_menu_up(&mut self) {
        self.menu_selected = self.cycle_menu_selection(Direction::Previous);
    }

    pub fn move_menu_down(&mut self) {
        self.menu_selected = self.cycle_menu_selection(Direction::Next);
    }

    pub fn select_start_game(&mut self) {
        self.menu_selected = MenuItem::StartGame;
    }

    fn cycle_menu_selection(&self, direction: Direction) -> MenuItem {
        let menu_items = self.visible_menu_items();
        let current_index = menu_items
            .iter()
            .position(|item| *item == self.menu_selected)
            .unwrap_or(0);
        let next_index = match direction {
            Direction::Previous => current_index
                .checked_sub(1)
                .unwrap_or_else(|| menu_items.len().saturating_sub(1)),
            Direction::Next => (current_index + 1)
                .checked_rem(menu_items.len())
                .unwrap_or(0),
        };
        menu_items
            .get(next_index)
            .copied()
            .unwrap_or(MenuItem::StartGame)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::config::AppConfig;

    fn new_app() -> App {
        App::new(AppConfig::default())
    }

    #[test]
    fn return_to_menu_with_start_selected_clears_practice_mode() {
        let mut app = new_app();

        app.set_practice_mode(true);
        app.return_to_menu_with_start_selected();

        assert_eq!(app.menu_selected(), MenuItem::StartGame);
        assert!(!app.is_practice_mode());
    }

    #[test]
    fn visible_menu_items_hide_incomplete_provider_entries() {
        let app = new_app();

        assert_eq!(
            app.visible_menu_items(),
            vec![
                MenuItem::StartGame,
                MenuItem::StartGameRhythm,
                MenuItem::PracticeMode,
                MenuItem::Stats,
                MenuItem::Config,
            ]
        );
    }

    #[test]
    fn visible_menu_items_include_ready_provider_entries() {
        let mut app = new_app();
        app.config.groq.model = "groq-model".to_string();
        assert!(!app.visible_menu_items().contains(&MenuItem::StartGameGroq));
        app.config.groq.api_key = "  ".into();
        assert!(!app.visible_menu_items().contains(&MenuItem::StartGameGroq));
        app.config.groq.api_key = "groq-key".to_string();

        assert_eq!(
            app.visible_menu_items(),
            vec![
                MenuItem::StartGame,
                MenuItem::StartGameGroq,
                MenuItem::StartGameRhythm,
                MenuItem::PracticeMode,
                MenuItem::Stats,
                MenuItem::Config,
            ]
        );
        app.move_menu_down();
        assert_eq!(app.menu_selected(), MenuItem::StartGameGroq);
        app.move_menu_down();
        assert_eq!(app.menu_selected(), MenuItem::StartGameRhythm);
        app.move_menu_up();
        assert_eq!(app.menu_selected(), MenuItem::StartGameGroq);
    }

    #[test]
    fn menu_navigation_skips_incomplete_provider_entries() {
        let mut app = new_app();

        app.move_menu_up();
        assert_eq!(app.menu_selected(), MenuItem::Config);
        app.move_menu_down();
        assert_eq!(app.menu_selected(), MenuItem::StartGame);

        app.move_menu_down();
        assert_eq!(app.menu_selected(), MenuItem::StartGameRhythm);

        app.move_menu_down();
        assert_eq!(app.menu_selected(), MenuItem::PracticeMode);

        app.move_menu_down();
        assert_eq!(app.menu_selected(), MenuItem::Stats);
    }
}
