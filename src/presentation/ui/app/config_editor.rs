use super::{App, ConfigField};

impl App {
    pub fn move_config_up(&mut self) {
        let idx = self.config_field_index();
        let next = if idx == 0 {
            ConfigField::ALL.len() - 1
        } else {
            idx - 1
        };
        self.config_field = ConfigField::ALL
            .get(next)
            .copied()
            .unwrap_or(self.config_field);
        self.move_config_cursor_to_end();
    }

    pub fn move_config_down(&mut self) {
        let idx = self.config_field_index();
        let next = (idx + 1) % ConfigField::ALL.len();
        self.config_field = ConfigField::ALL
            .get(next)
            .copied()
            .unwrap_or(self.config_field);
        self.move_config_cursor_to_end();
    }

    pub fn move_config_cursor_left(&mut self) {
        if self.config_field.accepts_text() {
            self.config_cursor_index = self.config_cursor_index.saturating_sub(1);
        }
    }

    pub fn move_config_cursor_right(&mut self) {
        if self.config_field.accepts_text() {
            self.config_cursor_index = self
                .config_cursor_index
                .saturating_add(1)
                .min(self.selected_config_field_len());
        }
    }

    pub fn edit_config_char(&mut self, ch: char) {
        if self.config_field.accepts_text() {
            let cursor_index = self.clamped_config_cursor_index();
            let Some(field) = self.selected_config_field_mut() else {
                return;
            };
            let byte_index = char_to_byte_index(field, cursor_index);
            field.insert(byte_index, ch);
            self.config_cursor_index = cursor_index.saturating_add(1);
        }
    }

    pub fn pop_config_char(&mut self) {
        if self.config_field.accepts_text() {
            let cursor_index = self.clamped_config_cursor_index();
            if cursor_index == 0 {
                return;
            }

            let Some(field) = self.selected_config_field_mut() else {
                return;
            };
            let start = char_to_byte_index(field, cursor_index - 1);
            let end = char_to_byte_index(field, cursor_index);
            field.replace_range(start..end, "");
            self.config_cursor_index = cursor_index - 1;
        }
    }

    pub fn toggle_sound_enabled(&mut self) {
        if let Some(draft) = &mut self.config_draft {
            draft.game.toggle_sound();
        }
    }

    fn selected_config_field_mut(&mut self) -> Option<&mut String> {
        let draft = self.config_draft.as_mut()?;
        Some(match self.config_field {
            ConfigField::GroqApiUrl => &mut draft.groq.api_url,
            ConfigField::GroqApiKey => &mut draft.groq.api_key,
            ConfigField::GroqModel => &mut draft.groq.model,
            ConfigField::GameTimeout => &mut draft.game.timeout,
            ConfigField::GameTextScale => &mut draft.game.text_scale,
            ConfigField::GameRhythmSpeed => &mut draft.game.rhythm_speed,
            ConfigField::GameFreq => &mut draft.game.freq,
            ConfigField::GameSoundEnabled => &mut draft.game.sound_enabled,
        })
    }

    fn selected_config_field(&self) -> &str {
        let draft = self.config_draft();
        match self.config_field {
            ConfigField::GroqApiUrl => &draft.groq.api_url,
            ConfigField::GroqApiKey => &draft.groq.api_key,
            ConfigField::GroqModel => &draft.groq.model,
            ConfigField::GameTimeout => &draft.game.timeout,
            ConfigField::GameTextScale => &draft.game.text_scale,
            ConfigField::GameRhythmSpeed => &draft.game.rhythm_speed,
            ConfigField::GameFreq => &draft.game.freq,
            ConfigField::GameSoundEnabled => &draft.game.sound_enabled,
        }
    }

    fn selected_config_field_len(&self) -> usize {
        if self.config_field.accepts_text() {
            self.selected_config_field().chars().count()
        } else {
            0
        }
    }

    fn clamped_config_cursor_index(&self) -> usize {
        self.config_cursor_index
            .min(self.selected_config_field_len())
    }

    pub(super) fn move_config_cursor_to_end(&mut self) {
        self.config_cursor_index = self.selected_config_field_len();
    }

    fn config_field_index(&self) -> usize {
        ConfigField::ALL
            .iter()
            .position(|field| *field == self.config_field)
            .unwrap_or(0)
    }
}

fn char_to_byte_index(value: &str, char_index: usize) -> usize {
    value
        .char_indices()
        .map(|(byte_index, _)| byte_index)
        .nth(char_index)
        .unwrap_or(value.len())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::config::{AppConfig, GameSettings, ProviderConfig};

    fn app_config() -> AppConfig {
        AppConfig {
            groq: ProviderConfig {
                api_url: "abc".into(),
                api_key: "secret".into(),
                model: "llama".into(),
            },
            game: GameSettings::default(),
        }
    }

    #[test]
    fn config_input_inserts_at_cursor_position() {
        let mut app = App::new(app_config());
        app.open_config();
        app.move_config_cursor_left();
        app.edit_config_char('X');

        assert_eq!(app.config_draft().groq.api_url, "abXc");
        assert_eq!(app.config_cursor_index(), 3);
    }

    #[test]
    fn config_backspace_deletes_before_cursor_position() {
        let mut app = App::new(app_config());
        app.open_config();
        app.move_config_cursor_left();
        app.pop_config_char();

        assert_eq!(app.config_draft().groq.api_url, "ac");
        assert_eq!(app.config_cursor_index(), 1);
    }

    #[test]
    fn config_cursor_stops_at_field_bounds() {
        let mut app = App::new(app_config());
        app.open_config();

        app.move_config_cursor_right();
        assert_eq!(app.config_cursor_index(), 3);

        app.move_config_cursor_left();
        app.move_config_cursor_left();
        app.move_config_cursor_left();
        app.move_config_cursor_left();
        assert_eq!(app.config_cursor_index(), 0);
    }

    #[test]
    fn moving_config_field_places_cursor_at_target_field_end() {
        let mut app = App::new(app_config());
        app.open_config();

        app.move_config_down();

        assert_eq!(app.config_field(), ConfigField::GroqApiKey);
        assert_eq!(app.config_cursor_index(), 6);
    }

    #[test]
    fn config_focus_cycles_from_groq_url_through_all_fields() {
        let mut app = App::new(app_config());
        app.open_config();
        for field in [
            ConfigField::GroqApiUrl,
            ConfigField::GroqApiKey,
            ConfigField::GroqModel,
            ConfigField::GameTimeout,
            ConfigField::GameTextScale,
            ConfigField::GameRhythmSpeed,
            ConfigField::GameFreq,
            ConfigField::GameSoundEnabled,
        ] {
            assert_eq!(app.config_field(), field);
            app.move_config_down();
        }
        assert_eq!(app.config_field(), ConfigField::GroqApiUrl);
        app.move_config_down();
        app.return_to_menu();
        app.open_config();
        assert_eq!(app.config_field(), ConfigField::GroqApiUrl);
    }

    #[test]
    fn sound_enabled_ignores_text_cursor_editing() {
        let mut app = App::new(app_config());
        app.open_config();
        app.move_config_up();

        app.move_config_cursor_left();
        app.edit_config_char('x');
        app.pop_config_char();

        assert_eq!(app.config_field(), ConfigField::GameSoundEnabled);
        assert_eq!(app.config_draft().game.sound_enabled, "false");
        assert_eq!(app.config_cursor_index(), 0);
    }
}
