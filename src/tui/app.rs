use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

use crate::ascii;

pub(crate) const MIN_WIDTH: u16 = 80;
pub(crate) const MIN_HEIGHT: u16 = 24;

pub(crate) const NOTICE_ASCII_ONLY: &str =
    "Only printable ASCII characters (codes 32-126) can be converted";
pub(crate) const NOTICE_PRINTABLE_ONLY: &str = "Only printable ASCII characters can be typed here";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum View {
    Table,
    Convert,
}

impl View {
    fn toggled(self) -> Self {
        match self {
            Self::Table => Self::Convert,
            Self::Convert => Self::Table,
        }
    }
}

/// A small single-line text editor. The cursor is a byte offset and is always
/// on a character boundary.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct TextField {
    value: String,
    cursor: usize,
}

impl TextField {
    pub(crate) fn value(&self) -> &str {
        &self.value
    }

    pub(crate) fn cursor(&self) -> usize {
        self.cursor
    }

    pub(crate) fn clear(&mut self) -> bool {
        let changed = !self.value.is_empty();
        self.value.clear();
        self.cursor = 0;
        changed
    }

    fn insert(&mut self, character: char) {
        self.value.insert(self.cursor, character);
        self.cursor += character.len_utf8();
    }

    fn previous_boundary(&self) -> Option<usize> {
        self.value[..self.cursor]
            .char_indices()
            .next_back()
            .map(|(index, _)| index)
    }

    fn next_boundary(&self) -> Option<usize> {
        self.value[self.cursor..]
            .chars()
            .next()
            .map(|character| self.cursor + character.len_utf8())
    }

    fn backspace(&mut self) -> bool {
        let Some(previous) = self.previous_boundary() else {
            return false;
        };
        self.value.remove(previous);
        self.cursor = previous;
        true
    }

    fn delete(&mut self) -> bool {
        if self.cursor >= self.value.len() {
            return false;
        }
        self.value.remove(self.cursor);
        true
    }

    fn move_left(&mut self) -> bool {
        let Some(previous) = self.previous_boundary() else {
            return false;
        };
        self.cursor = previous;
        true
    }

    fn move_right(&mut self) -> bool {
        let Some(next) = self.next_boundary() else {
            return false;
        };
        self.cursor = next;
        true
    }

    fn move_home(&mut self) -> bool {
        if self.cursor == 0 {
            return false;
        }
        self.cursor = 0;
        true
    }

    fn move_end(&mut self) -> bool {
        if self.cursor == self.value.len() {
            return false;
        }
        self.cursor = self.value.len();
        true
    }
}

#[derive(Debug)]
pub(crate) struct App {
    pub(crate) view: View,
    pub(crate) selected: usize,
    pub(crate) visible: Vec<u8>,
    pub(crate) table_offset: usize,
    pub(crate) table_rows: usize,
    pub(crate) filter: TextField,
    pub(crate) filter_active: bool,
    pub(crate) filter_scroll: usize,
    /// The first `g` of a vim-style `gg` jump is waiting for its second `g`.
    pending_g: bool,
    pub(crate) convert_input: TextField,
    pub(crate) convert_input_scroll: usize,
    pub(crate) convert_scroll: usize,
    pub(crate) convert_max_scroll: usize,
    pub(crate) convert_page: usize,
    pub(crate) convert_follow: bool,
    pub(crate) notice: Option<String>,
    pub(crate) should_quit: bool,
}

impl Default for App {
    fn default() -> Self {
        Self {
            view: View::Table,
            selected: 0,
            visible: (0..=127u8).collect(),
            table_offset: 0,
            table_rows: 1,
            filter: TextField::default(),
            filter_active: false,
            filter_scroll: 0,
            pending_g: false,
            convert_input: TextField::default(),
            convert_input_scroll: 0,
            convert_scroll: 0,
            convert_max_scroll: 0,
            convert_page: 1,
            convert_follow: true,
            notice: None,
            should_quit: false,
        }
    }
}

impl App {
    pub(crate) fn new() -> Self {
        Self::default()
    }

    pub(crate) fn selected_code(&self) -> Option<u8> {
        self.visible.get(self.selected).copied()
    }

    pub(crate) fn filter_text(&self) -> &str {
        self.filter.value()
    }

    pub(crate) fn set_table_rows(&mut self, rows: usize) {
        self.table_rows = rows.max(1);
        self.ensure_selected_visible();
    }

    /// Called by the renderer after it knows how many wrapped result lines
    /// exist and how many fit on screen.
    pub(crate) fn set_convert_layout(&mut self, max_scroll: usize, page: usize) {
        self.convert_max_scroll = max_scroll;
        self.convert_page = page.max(1);

        if self.convert_follow {
            self.convert_scroll = max_scroll;
        } else {
            self.convert_scroll = self.convert_scroll.min(max_scroll);
        }
    }

    fn ensure_selected_visible(&mut self) {
        if self.visible.is_empty() {
            self.selected = 0;
            self.table_offset = 0;
            return;
        }

        self.selected = self.selected.min(self.visible.len() - 1);

        if self.selected < self.table_offset {
            self.table_offset = self.selected;
        } else if self.selected >= self.table_offset.saturating_add(self.table_rows) {
            self.table_offset = self.selected + 1 - self.table_rows;
        }

        let max_offset = self.visible.len().saturating_sub(self.table_rows);
        self.table_offset = self.table_offset.min(max_offset);
    }

    fn refresh_visible(&mut self) {
        let previous_code = self.selected_code();
        self.visible = ascii::filter_codes(self.filter.value());
        self.selected = previous_code
            .and_then(|code| self.visible.iter().position(|&visible| visible == code))
            .unwrap_or(0);
        self.table_offset = 0;
        self.ensure_selected_visible();
    }

    fn move_selection(&mut self, delta: isize) {
        if self.visible.is_empty() {
            return;
        }

        let last = self.visible.len() - 1;
        self.selected = if delta < 0 {
            self.selected.saturating_sub(delta.unsigned_abs())
        } else {
            self.selected.saturating_add(delta as usize).min(last)
        };
        self.ensure_selected_visible();
    }

    fn move_page(&mut self, down: bool) {
        let amount = self.table_rows.max(1);
        if down {
            self.move_selection(amount.min(isize::MAX as usize) as isize);
        } else {
            self.move_selection(-(amount.min(isize::MAX as usize) as isize));
        }
    }

    fn select_first(&mut self) {
        if !self.visible.is_empty() {
            self.selected = 0;
            self.ensure_selected_visible();
        }
    }

    fn select_last(&mut self) {
        if !self.visible.is_empty() {
            self.selected = self.visible.len() - 1;
            self.ensure_selected_visible();
        }
    }

    fn begin_filter(&mut self) {
        self.filter_active = true;
        self.filter.move_end();
    }

    fn clear_filter(&mut self) {
        self.filter.clear();
        self.filter_active = false;
        self.refresh_visible();
    }

    fn convert_changed(&mut self) {
        self.convert_follow = true;
    }

    fn scroll_convert(&mut self, down: bool, amount: usize) {
        let maximum = self.convert_max_scroll;
        if maximum == 0 {
            self.convert_scroll = 0;
            self.convert_follow = true;
            return;
        }

        let base = if self.convert_follow {
            maximum
        } else {
            self.convert_scroll.min(maximum)
        };
        let next = if down {
            base.saturating_add(amount).min(maximum)
        } else {
            base.saturating_sub(amount)
        };

        self.convert_scroll = next;
        self.convert_follow = next >= maximum;
    }

    pub(crate) fn handle_key(&mut self, key: KeyEvent) {
        if key.kind == KeyEventKind::Release {
            return;
        }

        let control = key.modifiers.contains(KeyModifiers::CONTROL);
        if control && matches!(key.code, KeyCode::Char('c') | KeyCode::Char('C')) {
            self.should_quit = true;
            return;
        }

        if matches!(key.code, KeyCode::Tab | KeyCode::BackTab) {
            self.notice = None;
            self.pending_g = false;
            self.filter_active = false;
            self.view = self.view.toggled();
            return;
        }

        self.notice = None;

        match self.view {
            View::Table if self.filter_active => {
                self.pending_g = false;
                self.handle_filter_key(key);
            }
            View::Table => self.handle_table_key(key),
            View::Convert => {
                self.pending_g = false;
                self.handle_convert_key(key);
            }
        }
    }

    fn handle_table_key(&mut self, key: KeyEvent) {
        let plain = is_plain(&key);

        if self.pending_g {
            self.pending_g = false;
            if plain && matches!(key.code, KeyCode::Char('g')) {
                self.select_first();
                return;
            }
        }

        match key.code {
            KeyCode::Char('g') if plain => self.pending_g = true,
            KeyCode::Char('G') if plain => self.select_last(),
            KeyCode::Char('q' | 'Q') if plain => self.should_quit = true,
            KeyCode::Char('/') if plain => self.begin_filter(),
            KeyCode::Esc => self.clear_filter(),
            KeyCode::Up => self.move_selection(-1),
            KeyCode::Char('k') if plain => self.move_selection(-1),
            KeyCode::Down => self.move_selection(1),
            KeyCode::Char('j') if plain => self.move_selection(1),
            KeyCode::PageUp => self.move_page(false),
            KeyCode::PageDown => self.move_page(true),
            KeyCode::Home => self.select_first(),
            KeyCode::End => self.select_last(),
            _ => {}
        }
    }

    fn handle_filter_key(&mut self, key: KeyEvent) {
        let control = key.modifiers.contains(KeyModifiers::CONTROL);
        let plain = is_plain(&key);

        match key.code {
            KeyCode::Esc => self.clear_filter(),
            KeyCode::Enter => self.filter_active = false,
            KeyCode::Backspace => {
                if self.filter.backspace() {
                    self.refresh_visible();
                }
            }
            KeyCode::Delete => {
                if self.filter.delete() {
                    self.refresh_visible();
                }
            }
            KeyCode::Left => {
                self.filter.move_left();
            }
            KeyCode::Right => {
                self.filter.move_right();
            }
            KeyCode::Home => {
                self.filter.move_home();
            }
            KeyCode::End => {
                self.filter.move_end();
            }
            KeyCode::Char('u' | 'U') if control => {
                if self.filter.clear() {
                    self.refresh_visible();
                }
            }
            KeyCode::Char(character) if plain => {
                if is_printable_ascii(character) {
                    self.filter.insert(character);
                    self.refresh_visible();
                } else {
                    self.notice = Some(NOTICE_PRINTABLE_ONLY.to_owned());
                }
            }
            _ => {}
        }
    }

    fn handle_convert_key(&mut self, key: KeyEvent) {
        let control = key.modifiers.contains(KeyModifiers::CONTROL);
        let plain = is_plain(&key);

        match key.code {
            KeyCode::Esc => self.view = View::Table,
            KeyCode::Backspace => {
                if self.convert_input.backspace() {
                    self.convert_changed();
                }
            }
            KeyCode::Delete => {
                if self.convert_input.delete() {
                    self.convert_changed();
                }
            }
            KeyCode::Left => {
                self.convert_input.move_left();
            }
            KeyCode::Right => {
                self.convert_input.move_right();
            }
            KeyCode::Home => {
                self.convert_input.move_home();
            }
            KeyCode::End => {
                self.convert_input.move_end();
            }
            KeyCode::Up => self.scroll_convert(false, 1),
            KeyCode::Down => self.scroll_convert(true, 1),
            KeyCode::PageUp => {
                let page = self.convert_page;
                self.scroll_convert(false, page);
            }
            KeyCode::PageDown => {
                let page = self.convert_page;
                self.scroll_convert(true, page);
            }
            KeyCode::Char('u' | 'U') if control => {
                if self.convert_input.clear() {
                    self.convert_changed();
                }
            }
            KeyCode::Char(character) if plain => {
                if is_printable_ascii(character) {
                    self.convert_input.insert(character);
                    self.convert_changed();
                } else {
                    self.notice = Some(NOTICE_ASCII_ONLY.to_owned());
                }
            }
            _ => {}
        }
    }
}

fn is_plain(key: &KeyEvent) -> bool {
    !key.modifiers
        .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT)
}

fn is_printable_ascii(character: char) -> bool {
    (' '..='~').contains(&character)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(code: KeyCode) -> KeyEvent {
        KeyEvent::new(code, KeyModifiers::NONE)
    }

    fn key_with(code: KeyCode, modifiers: KeyModifiers) -> KeyEvent {
        KeyEvent::new(code, modifiers)
    }

    fn type_text(app: &mut App, text: &str) {
        for character in text.chars() {
            app.handle_key(key(KeyCode::Char(character)));
        }
    }

    #[test]
    fn text_field_supports_cursor_editing() {
        let mut field = TextField::default();
        field.insert('H');
        field.insert('i');
        assert_eq!(field.value(), "Hi");
        assert_eq!(field.cursor(), 2);

        assert!(field.move_left());
        assert_eq!(field.cursor(), 1);
        field.insert('!');
        assert_eq!(field.value(), "H!i");
        assert_eq!(field.cursor(), 2);

        assert!(field.backspace());
        assert_eq!(field.value(), "Hi");
        assert_eq!(field.cursor(), 1);

        assert!(field.delete());
        assert_eq!(field.value(), "H");
        assert_eq!(field.cursor(), 1);

        assert!(field.move_home());
        assert!(!field.move_home());
        field.insert('X');
        assert_eq!(field.value(), "XH");

        assert!(field.move_end());
        assert!(!field.move_end());
        assert!(field.clear());
        assert_eq!(field.value(), "");
        assert_eq!(field.cursor(), 0);
        assert!(!field.backspace());
        assert!(!field.delete());
    }

    #[test]
    fn app_starts_on_the_full_table_in_the_table_view() {
        let app = App::new();

        assert_eq!(app.view, View::Table);
        assert_eq!(app.visible.len(), 128);
        assert_eq!(app.selected_code(), Some(0));
        assert!(!app.should_quit);
        assert!(!app.filter_active);
    }

    #[test]
    fn table_navigation_clamps_and_scrolls_the_viewport() {
        let mut app = App::new();
        app.set_table_rows(10);

        app.handle_key(key(KeyCode::Down));
        assert_eq!(app.selected_code(), Some(1));
        app.handle_key(key(KeyCode::Char('j')));
        assert_eq!(app.selected_code(), Some(2));
        app.handle_key(key(KeyCode::Up));
        assert_eq!(app.selected_code(), Some(1));
        app.handle_key(key(KeyCode::Char('k')));
        assert_eq!(app.selected_code(), Some(0));
        app.handle_key(key(KeyCode::Up));
        assert_eq!(app.selected_code(), Some(0));

        app.handle_key(key(KeyCode::PageDown));
        assert_eq!(app.selected_code(), Some(10));
        assert_eq!(app.table_offset, 1);

        app.handle_key(key(KeyCode::End));
        assert_eq!(app.selected_code(), Some(127));
        assert_eq!(app.table_offset, 118);

        app.handle_key(key(KeyCode::Home));
        assert_eq!(app.selected_code(), Some(0));
        assert_eq!(app.table_offset, 0);
    }

    #[test]
    fn vim_gg_jumps_to_the_top_and_shift_g_to_the_bottom() {
        let mut app = App::new();
        app.set_table_rows(10);
        for _ in 0..50 {
            app.handle_key(key(KeyCode::Down));
        }
        assert_eq!(app.selected_code(), Some(50));
        assert_eq!(app.table_offset, 41);

        app.handle_key(key_with(KeyCode::Char('G'), KeyModifiers::SHIFT));
        assert_eq!(app.selected_code(), Some(127));
        assert_eq!(app.table_offset, 118);

        app.handle_key(key(KeyCode::Char('g')));
        assert_eq!(app.selected_code(), Some(127));
        assert_eq!(app.table_offset, 118);
        app.handle_key(key(KeyCode::Char('g')));
        assert_eq!(app.selected_code(), Some(0));
        assert_eq!(app.table_offset, 0);
    }

    #[test]
    fn a_single_g_does_not_jump_and_other_keys_cancel_it() {
        let mut app = App::new();
        app.set_table_rows(10);
        for _ in 0..20 {
            app.handle_key(key(KeyCode::Down));
        }
        assert_eq!(app.selected_code(), Some(20));

        app.handle_key(key(KeyCode::Char('g')));
        app.handle_key(key(KeyCode::Char('j')));
        assert_eq!(app.selected_code(), Some(21));

        app.handle_key(key(KeyCode::Char('g')));
        app.handle_key(key(KeyCode::Char('g')));
        assert_eq!(app.selected_code(), Some(0));

        app.handle_key(key(KeyCode::Char('G')));
        assert_eq!(app.selected_code(), Some(127));
        app.handle_key(key(KeyCode::Char('g')));
        app.handle_key(key(KeyCode::Char('k')));
        assert_eq!(app.selected_code(), Some(126));
    }

    #[test]
    fn vim_jumps_use_the_filtered_results() {
        let mut app = App::new();
        app.set_table_rows(5);
        app.handle_key(key(KeyCode::Char('/')));
        type_text(&mut app, "printable");
        app.handle_key(key(KeyCode::Enter));
        assert_eq!(app.visible.first(), Some(&33));
        assert_eq!(app.visible.last(), Some(&126));

        app.handle_key(key(KeyCode::Char('G')));
        assert_eq!(app.selected_code(), Some(126));
        assert_eq!(app.table_offset, 89);

        app.handle_key(key(KeyCode::Char('g')));
        app.handle_key(key(KeyCode::Char('g')));
        assert_eq!(app.selected_code(), Some(33));
        assert_eq!(app.table_offset, 0);
    }

    #[test]
    fn pending_g_is_cleared_when_leaving_the_table_view() {
        let mut app = App::new();
        app.set_table_rows(10);
        for _ in 0..40 {
            app.handle_key(key(KeyCode::Down));
        }
        assert_eq!(app.selected_code(), Some(40));

        app.handle_key(key(KeyCode::Char('g')));
        app.handle_key(key(KeyCode::Tab));
        assert_eq!(app.view, View::Convert);
        app.handle_key(key(KeyCode::Char('g')));
        assert_eq!(app.convert_input.value(), "g");
        app.handle_key(key(KeyCode::Esc));
        assert_eq!(app.view, View::Table);

        app.handle_key(key(KeyCode::Char('g')));
        assert_eq!(app.selected_code(), Some(40));
        app.handle_key(key(KeyCode::Char('g')));
        assert_eq!(app.selected_code(), Some(0));
    }

    #[test]
    fn pending_g_is_cleared_when_editing_the_filter() {
        let mut app = App::new();
        app.set_table_rows(10);
        for _ in 0..40 {
            app.handle_key(key(KeyCode::Down));
        }
        assert_eq!(app.selected_code(), Some(40));

        app.handle_key(key(KeyCode::Char('g')));
        app.handle_key(key(KeyCode::Char('/')));
        assert!(app.filter_active);
        app.handle_key(key(KeyCode::Esc));
        assert_eq!(app.selected_code(), Some(40));

        app.handle_key(key(KeyCode::Char('g')));
        assert_eq!(app.selected_code(), Some(40));
        app.handle_key(key(KeyCode::Char('g')));
        assert_eq!(app.selected_code(), Some(0));
    }

    #[test]
    fn filter_narrows_the_table_and_preserves_selection_when_possible() {
        let mut app = App::new();
        app.set_table_rows(5);

        for _ in 0..65 {
            app.handle_key(key(KeyCode::Down));
        }
        assert_eq!(app.selected_code(), Some(65));

        app.handle_key(key(KeyCode::Char('/')));
        assert!(app.filter_active);
        type_text(&mut app, "0x41");
        assert_eq!(app.filter_text(), "0x41");
        assert_eq!(app.visible, vec![65]);
        assert_eq!(app.selected_code(), Some(65));

        app.handle_key(key(KeyCode::Enter));
        assert!(!app.filter_active);
        assert_eq!(app.visible, vec![65]);

        type_text(&mut app, "j");
        assert_eq!(app.filter_text(), "0x41");
        assert_eq!(app.visible, vec![65]);

        app.handle_key(key(KeyCode::Esc));
        assert_eq!(app.filter_text(), "");
        assert_eq!(app.visible.len(), 128);
        assert_eq!(app.selected_code(), Some(65));
    }

    #[test]
    fn filter_can_match_nothing_without_breaking_navigation() {
        let mut app = App::new();
        app.handle_key(key(KeyCode::Char('/')));
        type_text(&mut app, "zzzz");

        assert!(app.visible.is_empty());
        assert_eq!(app.selected_code(), None);
        app.handle_key(key(KeyCode::Enter));
        app.handle_key(key(KeyCode::Down));
        app.handle_key(key(KeyCode::PageDown));
        app.handle_key(key(KeyCode::Home));
        app.handle_key(key(KeyCode::End));
        assert_eq!(app.selected_code(), None);

        app.handle_key(key(KeyCode::Char('/')));
        app.handle_key(key(KeyCode::Esc));
        assert_eq!(app.visible.len(), 128);
    }

    #[test]
    fn filter_accepts_editing_keys_and_rejects_non_ascii() {
        let mut app = App::new();
        app.handle_key(key(KeyCode::Char('/')));
        type_text(&mut app, "spac");
        assert_eq!(app.visible, vec![32]);

        app.handle_key(key(KeyCode::Left));
        app.handle_key(key(KeyCode::Char('e')));
        assert_eq!(app.filter_text(), "spaec");
        app.handle_key(key(KeyCode::Backspace));
        assert_eq!(app.filter_text(), "spac");
        app.handle_key(key(KeyCode::Delete));
        assert_eq!(app.filter_text(), "spa");
        app.handle_key(key(KeyCode::Home));
        app.handle_key(key(KeyCode::Char('x')));
        assert_eq!(app.filter_text(), "xspa");

        app.handle_key(key(KeyCode::Char('é')));
        assert_eq!(app.filter_text(), "xspa");
        assert_eq!(app.notice.as_deref(), Some(NOTICE_PRINTABLE_ONLY));

        app.handle_key(key_with(KeyCode::Char('u'), KeyModifiers::CONTROL));
        assert_eq!(app.filter_text(), "");
        assert_eq!(app.visible.len(), 128);
    }

    #[test]
    fn tab_switches_views_and_commits_the_filter() {
        let mut app = App::new();
        app.handle_key(key(KeyCode::Char('/')));
        type_text(&mut app, "tab");
        assert!(app.filter_active);

        app.handle_key(key(KeyCode::Tab));
        assert_eq!(app.view, View::Convert);
        assert!(!app.filter_active);
        assert_eq!(app.filter_text(), "tab");

        app.handle_key(key(KeyCode::BackTab));
        assert_eq!(app.view, View::Table);
        assert_eq!(app.visible, vec![9, 11]);
    }

    #[test]
    fn convert_view_accepts_printable_ascii_and_edits_like_a_text_field() {
        let mut app = App::new();
        app.handle_key(key(KeyCode::Tab));
        assert_eq!(app.view, View::Convert);

        type_text(&mut app, "Hi there");
        assert_eq!(app.convert_input.value(), "Hi there");
        assert_eq!(app.convert_input.cursor(), 8);

        app.handle_key(key(KeyCode::Home));
        app.handle_key(key(KeyCode::Right));
        app.handle_key(key(KeyCode::Char('!')));
        assert_eq!(app.convert_input.value(), "H!i there");

        app.handle_key(key(KeyCode::Backspace));
        assert_eq!(app.convert_input.value(), "Hi there");

        app.handle_key(key(KeyCode::Delete));
        assert_eq!(app.convert_input.value(), "H there");

        app.handle_key(key(KeyCode::End));
        app.handle_key(key(KeyCode::Backspace));
        app.handle_key(key(KeyCode::Backspace));
        assert_eq!(app.convert_input.value(), "H the");

        app.handle_key(key(KeyCode::Char('q')));
        assert_eq!(app.convert_input.value(), "H theq");
        assert!(!app.should_quit);

        app.handle_key(key_with(KeyCode::Char('u'), KeyModifiers::CONTROL));
        assert_eq!(app.convert_input.value(), "");
        app.handle_key(key_with(KeyCode::Char('c'), KeyModifiers::CONTROL));
        assert!(app.should_quit);
    }

    #[test]
    fn convert_view_rejects_non_ascii_and_non_printable_input() {
        let mut app = App::new();
        app.handle_key(key(KeyCode::Tab));

        for character in ['é', '😀', '\u{200b}', '\u{7f}'] {
            app.handle_key(key(KeyCode::Char(character)));
        }

        assert_eq!(app.convert_input.value(), "");
        assert_eq!(app.notice.as_deref(), Some(NOTICE_ASCII_ONLY));

        type_text(&mut app, " ok ");
        assert_eq!(app.convert_input.value(), " ok ");
        assert_eq!(app.notice, None);
    }

    #[test]
    fn convert_scroll_follows_output_until_the_user_scrolls_away() {
        let mut app = App::new();
        app.handle_key(key(KeyCode::Tab));
        app.set_convert_layout(20, 5);

        assert_eq!(app.convert_scroll, 20);
        assert!(app.convert_follow);

        app.handle_key(key(KeyCode::PageUp));
        assert_eq!(app.convert_scroll, 15);
        assert!(!app.convert_follow);

        app.handle_key(key(KeyCode::Up));
        assert_eq!(app.convert_scroll, 14);

        app.handle_key(key(KeyCode::PageDown));
        assert_eq!(app.convert_scroll, 19);
        assert!(!app.convert_follow);

        app.handle_key(key(KeyCode::PageDown));
        assert_eq!(app.convert_scroll, 20);
        assert!(app.convert_follow);

        app.handle_key(key(KeyCode::PageUp));
        app.handle_key(key(KeyCode::Char('a')));
        app.set_convert_layout(22, 5);
        assert_eq!(app.convert_scroll, 22);
        assert!(app.convert_follow);
    }

    #[test]
    fn escape_returns_to_the_table_and_ctrl_c_always_quits() {
        let mut app = App::new();
        app.handle_key(key(KeyCode::Tab));
        type_text(&mut app, "abc");

        app.handle_key(key(KeyCode::Esc));
        assert_eq!(app.view, View::Table);
        assert_eq!(app.convert_input.value(), "abc");

        app.handle_key(key(KeyCode::Char('q')));
        assert!(app.should_quit);
    }

    #[test]
    fn release_events_are_ignored() {
        let mut app = App::new();
        let mut event = key(KeyCode::Char('q'));
        event.kind = KeyEventKind::Release;
        app.handle_key(event);
        assert!(!app.should_quit);

        app.handle_key(key(KeyCode::Tab));
        let mut event = key(KeyCode::Char('a'));
        event.kind = KeyEventKind::Release;
        app.handle_key(event);
        assert_eq!(app.convert_input.value(), "");
    }
}
