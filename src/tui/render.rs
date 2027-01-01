use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Layout, Position, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{
        Block, Cell, HighlightSpacing, Padding, Paragraph, Row, Scrollbar, ScrollbarOrientation,
        ScrollbarState, Table, TableState, Wrap,
    },
};

use super::app::{App, MIN_HEIGHT, MIN_WIDTH, View};
use crate::ascii;

const TAB_HINT: &str =
    " ↑↓/jk Move  gg/G Top/Bottom  PgUp/PgDn Page  / Filter  Tab Convert  q Quit";
const FILTERED_TAB_HINT: &str =
    " ↑↓/jk Move  gg/G Top/Bottom  / Edit filter  Esc Clear  Tab Convert  q Quit";
const FILTER_EDIT_HINT: &str =
    " Enter Apply  Esc Clear  Ctrl+U Clear all  Tab Convert  Ctrl+C Quit";
const CONVERT_HINT: &str = " ←→ Edit  Ctrl+U Clear  ↑↓ Scroll  Tab/Esc Table  Ctrl+C Quit";

fn accent() -> Style {
    Style::new().fg(Color::Cyan).add_modifier(Modifier::BOLD)
}

fn muted() -> Style {
    Style::new().fg(Color::DarkGray)
}

fn warning() -> Style {
    Style::new().fg(Color::Yellow).add_modifier(Modifier::BOLD)
}

fn panel(title: &'static str) -> Block<'static> {
    Block::bordered()
        .border_style(muted())
        .title(Line::from(Span::styled(format!(" {title} "), accent())))
}

fn padded_panel(title: &'static str) -> Block<'static> {
    panel(title).padding(Padding::horizontal(1))
}

pub(crate) fn render(frame: &mut Frame, app: &mut App) {
    let area = frame.area();
    if area.width < MIN_WIDTH || area.height < MIN_HEIGHT {
        render_too_small(frame, area);
        return;
    }

    let [header_area, main_area, footer_area] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Min(0),
        Constraint::Length(2),
    ])
    .areas(area);

    render_header(frame, header_area, app);
    match app.view {
        View::Table => render_table_view(frame, main_area, footer_area, app),
        View::Convert => render_convert_view(frame, main_area, footer_area, app),
    }
}

fn render_header(frame: &mut Frame, area: Rect, app: &App) {
    let mut spans = vec![
        Span::styled(" ascii ", accent()),
        Span::raw("  "),
        tab_span("Table", app.view == View::Table),
        Span::raw("  "),
        tab_span("Convert", app.view == View::Convert),
    ];
    let left_width: usize = spans.iter().map(Span::width).sum();
    let status = header_status(app);
    let gap = usize::from(area.width)
        .saturating_sub(left_width + status.len())
        .max(1);
    spans.push(Span::raw(" ".repeat(gap)));
    spans.push(Span::styled(status, muted()));

    frame.render_widget(Paragraph::new(Line::from(spans)), area);
}

fn tab_span(label: &'static str, active: bool) -> Span<'static> {
    if active {
        Span::styled(
            format!("[{label}]"),
            accent().add_modifier(Modifier::UNDERLINED),
        )
    } else {
        Span::styled(format!(" {label} "), muted())
    }
}

fn header_status(app: &App) -> String {
    match app.view {
        View::Table if app.filter_text().is_empty() => format!("{} codes", app.visible.len()),
        View::Table => format!("{} of 128 codes", app.visible.len()),
        View::Convert => "Live conversion".to_owned(),
    }
}

fn render_table_view(frame: &mut Frame, area: Rect, footer_area: Rect, app: &mut App) {
    let [table_area, detail_area] =
        Layout::horizontal([Constraint::Percentage(58), Constraint::Percentage(42)])
            .spacing(1)
            .areas(area);

    render_code_table(frame, table_area, app);
    render_details(frame, detail_area, app);
    render_table_footer(frame, footer_area, app);
}

fn render_code_table(frame: &mut Frame, area: Rect, app: &mut App) {
    let block = panel("Codes");
    let inner = block.inner(area);
    frame.render_widget(block, area);

    if inner.width == 0 || inner.height == 0 {
        return;
    }

    let rows_height = inner.height.saturating_sub(1).max(1);
    app.set_table_rows(usize::from(rows_height));

    if app.visible.is_empty() {
        app.table_offset = 0;
        let message = vec![
            Line::from(Span::styled("No codes match the filter", warning())),
            Line::from(""),
            Line::from(Span::styled(
                format!("Filter: {}", app.filter_text()),
                muted(),
            )),
            Line::from("Press Esc to clear it"),
        ];
        let message_area = centered_rect(inner, inner.width.min(38), inner.height.min(5));
        frame.render_widget(
            Paragraph::new(message)
                .alignment(Alignment::Center)
                .wrap(Wrap { trim: true }),
            message_area,
        );
        return;
    }

    let table_width = inner.width.saturating_sub(1);
    let table_area = Rect::new(inner.x, inner.y, table_width, inner.height);

    let header = Row::new(vec!["DEC", "HEX", "CHAR", "NAME"]).style(accent());
    let rows: Vec<Row> = app
        .visible
        .iter()
        .map(|&code| {
            Row::new(vec![
                Cell::from(format!("{code:>3}")),
                Cell::from(ascii::hex(code)),
                Cell::from(ascii::symbol(code)),
                Cell::from(ascii::name(code)),
            ])
        })
        .collect();

    let table = Table::new(
        rows,
        [
            Constraint::Length(3),
            Constraint::Length(4),
            Constraint::Length(4),
            Constraint::Fill(1),
        ],
    )
    .header(header)
    .column_spacing(1)
    .highlight_spacing(HighlightSpacing::Always)
    .highlight_symbol("▸ ")
    .row_highlight_style(Style::new().add_modifier(Modifier::REVERSED | Modifier::BOLD));

    let mut state = TableState::default()
        .with_offset(app.table_offset)
        .with_selected(Some(app.selected));
    frame.render_stateful_widget(table, table_area, &mut state);
    app.table_offset = state.offset();

    if app.visible.len() > usize::from(rows_height) {
        let scroll_area = Rect::new(inner.x + table_width, inner.y + 1, 1, rows_height);
        let mut scrollbar_state = ScrollbarState::new(app.visible.len())
            .position(app.table_offset)
            .viewport_content_length(usize::from(rows_height));
        let scrollbar = Scrollbar::new(ScrollbarOrientation::VerticalRight)
            .begin_symbol(None)
            .end_symbol(None)
            .track_symbol(Some("│"))
            .thumb_symbol("█")
            .track_style(muted())
            .thumb_style(accent());
        frame.render_stateful_widget(scrollbar, scroll_area, &mut scrollbar_state);
    }
}

fn render_details(frame: &mut Frame, area: Rect, app: &App) {
    let block = padded_panel("Selected");
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let Some(code) = app.selected_code() else {
        let message_area = centered_rect(inner, inner.width.min(36), inner.height.min(3));
        frame.render_widget(
            Paragraph::new(vec![
                Line::from(Span::styled("No code selected", warning())),
                Line::from(Span::styled("Clear the filter to see codes", muted())),
            ])
            .alignment(Alignment::Center)
            .wrap(Wrap { trim: true }),
            message_area,
        );
        return;
    };

    frame.render_widget(
        Paragraph::new(detail_lines(code)).wrap(Wrap { trim: false }),
        inner,
    );
}

fn detail_lines(code: u8) -> Vec<Line<'static>> {
    vec![
        Line::from(Span::styled(ascii::symbol(code), accent())),
        Line::from(Span::styled(
            ascii::name(code),
            Style::new().add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
        detail_line("Decimal", code.to_string()),
        detail_line("Hex", ascii::hex(code)),
        detail_line("Octal", format!("{code:03o}")),
        detail_line("Binary", ascii::binary(code)),
        Line::from(""),
        detail_line("Category", ascii::category(code).label().to_owned()),
    ]
}

fn detail_line(label: &'static str, value: String) -> Line<'static> {
    Line::from(vec![
        Span::styled(format!("{label:<9}"), muted()),
        Span::raw(" "),
        Span::raw(value),
    ])
}

fn render_table_footer(frame: &mut Frame, area: Rect, app: &App) {
    let [status_area, hint_area] =
        Layout::vertical([Constraint::Length(1), Constraint::Length(1)]).areas(area);

    if let Some(notice) = &app.notice {
        frame.render_widget(
            Paragraph::new(Line::from(Span::styled(format!(" ! {notice}"), warning()))),
            status_area,
        );
    } else if app.filter_active {
        render_filter_editor(frame, status_area, app);
    } else if !app.filter_text().is_empty() {
        frame.render_widget(
            Paragraph::new(Line::from(vec![
                Span::styled(" Filter: ", accent()),
                Span::raw(app.filter_text().to_owned()),
            ])),
            status_area,
        );
    } else if let Some(code) = app.selected_code() {
        frame.render_widget(
            Paragraph::new(Line::from(vec![
                Span::styled(" Selected  ", muted()),
                Span::styled(ascii::symbol(code), accent()),
                Span::raw("  "),
                Span::raw(ascii::name(code).to_owned()),
                Span::styled(format!("  {code}  {}", ascii::hex(code)), muted()),
            ])),
            status_area,
        );
    }

    let hint = if app.filter_active {
        FILTER_EDIT_HINT
    } else if app.filter_text().is_empty() {
        TAB_HINT
    } else {
        FILTERED_TAB_HINT
    };
    render_hint(frame, hint_area, hint);
}

fn render_filter_editor(frame: &mut Frame, area: Rect, app: &App) {
    let matches = match app.visible.len() {
        1 => "1 match".to_owned(),
        count => format!("{count} matches"),
    };
    let count_width = u16::try_from(matches.len()).unwrap_or(u16::MAX);
    let [input_area, count_area] =
        Layout::horizontal([Constraint::Min(0), Constraint::Length(count_width)]).areas(area);

    let text_width = usize::from(input_area.width.saturating_sub(2)).max(1);
    let cursor = app.filter.cursor();
    let characters: Vec<char> = app.filter_text().chars().collect();
    let mut scroll = app.filter_scroll;
    adjust_horizontal_scroll(&mut scroll, cursor, characters.len(), text_width);
    let visible: String = characters.iter().skip(scroll).take(text_width).collect();

    frame.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled("/ ", accent()),
            Span::raw(visible),
        ])),
        input_area,
    );
    frame.render_widget(
        Paragraph::new(Line::from(Span::styled(matches, muted()))),
        count_area,
    );

    if input_area.width >= 2 {
        let cursor_x = input_area
            .x
            .saturating_add(2)
            .saturating_add(u16::try_from(cursor.saturating_sub(scroll)).unwrap_or(u16::MAX))
            .min(input_area.right().saturating_sub(1));
        frame.set_cursor_position(Position::new(cursor_x, input_area.y));
    }
}

fn render_convert_view(frame: &mut Frame, area: Rect, footer_area: Rect, app: &mut App) {
    let [input_area, results_area] =
        Layout::vertical([Constraint::Length(3), Constraint::Min(0)]).areas(area);

    render_convert_input(frame, input_area, app);
    render_convert_results(frame, results_area, app);
    render_convert_footer(frame, footer_area, app);
}

fn render_convert_input(frame: &mut Frame, area: Rect, app: &mut App) {
    let block = padded_panel("Input");
    let inner = block.inner(area);
    frame.render_widget(block, area);

    if inner.width == 0 || inner.height == 0 {
        return;
    }

    let text_width = usize::from(inner.width.saturating_sub(2)).max(1);
    let cursor = app.convert_input.cursor();
    let characters: Vec<char> = app.convert_input.value().chars().collect();
    let mut scroll = app.convert_input_scroll;
    adjust_horizontal_scroll(&mut scroll, cursor, characters.len(), text_width);
    app.convert_input_scroll = scroll;

    let visible: String = characters.iter().skip(scroll).take(text_width).collect();

    let mut spans = vec![Span::styled("> ", accent())];
    if app.convert_input.value().is_empty() {
        spans.push(Span::raw(" "));
        spans.push(Span::styled("Type printable ASCII text...", muted()));
    } else {
        spans.push(Span::raw(visible));
    }
    frame.render_widget(Paragraph::new(Line::from(spans)), inner);

    if inner.width >= 2 {
        let cursor_x = inner
            .x
            .saturating_add(2)
            .saturating_add(u16::try_from(cursor.saturating_sub(scroll)).unwrap_or(u16::MAX))
            .min(inner.right().saturating_sub(1));
        frame.set_cursor_position(Position::new(cursor_x, inner.y));
    }
}

fn render_convert_results(frame: &mut Frame, area: Rect, app: &mut App) {
    let [decimal_area, hex_area, binary_area] = Layout::vertical([
        Constraint::Fill(1),
        Constraint::Fill(1),
        Constraint::Fill(1),
    ])
    .areas(area);

    let decimal_block = padded_panel("Decimal");
    let hex_block = padded_panel("Hexadecimal (0x)");
    let binary_block = padded_panel("Binary");
    let decimal_inner = decimal_block.inner(decimal_area);
    let hex_inner = hex_block.inner(hex_area);
    let binary_inner = binary_block.inner(binary_area);

    let input = app.convert_input.value();
    let empty = input.is_empty();
    let decimal_lines = wrap_tokens(
        &ascii::tokens(input, ascii::OutputFormat::Decimal),
        decimal_inner.width,
    );
    let hex_lines = wrap_tokens(
        &ascii::tokens(input, ascii::OutputFormat::Hex),
        hex_inner.width,
    );
    let binary_lines = wrap_tokens(
        &ascii::tokens(input, ascii::OutputFormat::Binary),
        binary_inner.width,
    );

    let page = usize::from(
        decimal_inner
            .height
            .min(hex_inner.height)
            .min(binary_inner.height)
            .max(1),
    );
    let decimal_max = line_scroll_limit(decimal_lines.len(), decimal_inner.height);
    let hex_max = line_scroll_limit(hex_lines.len(), hex_inner.height);
    let binary_max = line_scroll_limit(binary_lines.len(), binary_inner.height);
    let max_scroll = decimal_max.max(hex_max).max(binary_max);
    app.set_convert_layout(max_scroll, page);
    let scroll = app.convert_scroll;

    frame.render_widget(decimal_block, decimal_area);
    frame.render_widget(hex_block, hex_area);
    frame.render_widget(binary_block, binary_area);

    if empty {
        frame.render_widget(
            Paragraph::new(Span::styled(
                "Decimal codes will appear here as you type.",
                muted(),
            )),
            decimal_inner,
        );
        frame.render_widget(
            Paragraph::new(Span::styled(
                "0x-prefixed hex codes will appear here as you type.",
                muted(),
            )),
            hex_inner,
        );
        frame.render_widget(
            Paragraph::new(Span::styled(
                "8-bit binary codes will appear here as you type.",
                muted(),
            )),
            binary_inner,
        );
    } else {
        let decimal_text: Vec<Line> = decimal_lines.into_iter().map(Line::from).collect();
        let hex_text: Vec<Line> = hex_lines.into_iter().map(Line::from).collect();
        let binary_text: Vec<Line> = binary_lines.into_iter().map(Line::from).collect();
        frame.render_widget(
            Paragraph::new(decimal_text).scroll((scroll_u16(scroll.min(decimal_max)), 0)),
            decimal_inner,
        );
        frame.render_widget(
            Paragraph::new(hex_text).scroll((scroll_u16(scroll.min(hex_max)), 0)),
            hex_inner,
        );
        frame.render_widget(
            Paragraph::new(binary_text).scroll((scroll_u16(scroll.min(binary_max)), 0)),
            binary_inner,
        );
    }
}

/// How many lines a panel of `height` rows can scroll before showing its last
/// line at the bottom of the panel.
fn line_scroll_limit(line_count: usize, height: u16) -> usize {
    line_count.saturating_sub(usize::from(height))
}

fn scroll_u16(scroll: usize) -> u16 {
    u16::try_from(scroll).unwrap_or(u16::MAX)
}

/// Greedily pack space-separated tokens into lines of at most `width` cells.
/// Results are ASCII, so byte length and display width are the same.
fn wrap_tokens(tokens: &[String], width: u16) -> Vec<String> {
    let width = usize::from(width.max(1));
    let mut lines = Vec::new();
    let mut current = String::new();

    for token in tokens {
        if token.len() > width {
            if !current.is_empty() {
                lines.push(std::mem::take(&mut current));
            }
            let mut start = 0;
            while start < token.len() {
                let end = (start + width).min(token.len());
                lines.push(token[start..end].to_owned());
                start = end;
            }
            continue;
        }

        if current.is_empty() {
            current.push_str(token);
        } else if current.len() + 1 + token.len() <= width {
            current.push(' ');
            current.push_str(token);
        } else {
            lines.push(std::mem::take(&mut current));
            current.push_str(token);
        }
    }

    if !current.is_empty() {
        lines.push(current);
    }

    lines
}

fn render_convert_footer(frame: &mut Frame, area: Rect, app: &App) {
    let [status_area, hint_area] =
        Layout::vertical([Constraint::Length(1), Constraint::Length(1)]).areas(area);

    if let Some(notice) = &app.notice {
        frame.render_widget(
            Paragraph::new(Line::from(Span::styled(format!(" ! {notice}"), warning()))),
            status_area,
        );
    } else {
        let count = app.convert_input.value().chars().count();
        let status = if count == 0 {
            Span::styled(
                " Start typing to see decimal, 0x hex, and binary codes",
                muted(),
            )
        } else {
            Span::styled(
                format!(" {count} character{}", if count == 1 { "" } else { "s" }),
                muted(),
            )
        };

        if app.convert_max_scroll > 0 {
            let indicator = format!(
                "↑↓ {}/{} ",
                app.convert_scroll.min(app.convert_max_scroll),
                app.convert_max_scroll
            );
            let indicator_width = u16::try_from(indicator.len()).unwrap_or(u16::MAX);
            let [left_area, right_area] =
                Layout::horizontal([Constraint::Min(0), Constraint::Length(indicator_width)])
                    .areas(status_area);
            frame.render_widget(Paragraph::new(Line::from(status)), left_area);
            frame.render_widget(
                Paragraph::new(Line::from(Span::styled(indicator, muted()))),
                right_area,
            );
        } else {
            frame.render_widget(Paragraph::new(Line::from(status)), status_area);
        }
    }

    render_hint(frame, hint_area, CONVERT_HINT);
}

fn render_hint(frame: &mut Frame, area: Rect, hint: &'static str) {
    frame.render_widget(
        Paragraph::new(Line::from(Span::styled(hint, muted()))),
        area,
    );
}

fn render_too_small(frame: &mut Frame, area: Rect) {
    let message = vec![
        Line::from(Span::styled("Terminal too small", warning())),
        Line::from(format!("Current: {} x {}", area.width, area.height)),
        Line::from(format!("Needs at least: {MIN_WIDTH} x {MIN_HEIGHT}")),
        Line::from(""),
        Line::from(Span::styled("Resize or press Ctrl+C to quit", muted())),
    ];
    let message_area = centered_rect(area, area.width.min(42), area.height.min(5));
    frame.render_widget(
        Paragraph::new(message).alignment(Alignment::Center),
        message_area,
    );
}

fn centered_rect(area: Rect, width: u16, height: u16) -> Rect {
    let width = width.min(area.width);
    let height = height.min(area.height);
    Rect::new(
        area.x + (area.width - width) / 2,
        area.y + (area.height - height) / 2,
        width,
        height,
    )
}

fn adjust_horizontal_scroll(scroll: &mut usize, cursor: usize, text_len: usize, width: usize) {
    let width = width.max(1);
    if cursor < *scroll {
        *scroll = cursor;
    } else if cursor >= scroll.saturating_add(width) {
        *scroll = cursor + 1 - width;
    }

    let max_scroll = text_len.saturating_add(1).saturating_sub(width);
    *scroll = (*scroll).min(max_scroll);
}

#[cfg(test)]
mod tests {
    use super::super::app::{NOTICE_ASCII_ONLY, NOTICE_PRINTABLE_ONLY};
    use super::*;
    use ratatui::{
        Terminal,
        backend::TestBackend,
        crossterm::event::{KeyCode, KeyEvent, KeyModifiers},
    };

    struct Rendered {
        lines: Vec<String>,
        cursor_visible: bool,
        cursor: Position,
    }

    impl Rendered {
        fn text(&self) -> String {
            self.lines.join("\n")
        }
    }

    fn key(code: KeyCode) -> KeyEvent {
        KeyEvent::new(code, KeyModifiers::NONE)
    }

    fn type_text(app: &mut App, text: &str) {
        for character in text.chars() {
            app.handle_key(key(KeyCode::Char(character)));
        }
    }

    fn draw(app: &mut App, width: u16, height: u16) -> Rendered {
        let backend = TestBackend::new(width, height);
        let mut terminal = Terminal::new(backend).expect("test terminal should start");
        terminal
            .draw(|frame| render(frame, app))
            .expect("test frame should render");

        let backend = terminal.backend();
        let buffer = backend.buffer();
        let area = buffer.area;
        let mut lines = Vec::new();
        for y in area.y..area.bottom() {
            let mut line = String::new();
            for x in area.x..area.right() {
                if let Some(cell) = buffer.cell(Position::new(x, y)) {
                    line.push_str(cell.symbol());
                }
            }
            lines.push(line);
        }

        Rendered {
            lines,
            cursor_visible: backend.cursor_visible(),
            cursor: backend.cursor_position(),
        }
    }

    #[test]
    fn table_view_renders_codes_details_and_hints_at_80x24() {
        let mut app = App::new();
        let rendered = draw(&mut app, 80, 24);
        let text = rendered.text();

        assert_eq!(rendered.lines.len(), 24);
        assert!(!rendered.cursor_visible);
        assert!(text.contains("[Table]"));
        assert!(text.contains("Convert"));
        assert!(text.contains("128 codes"));
        assert!(text.contains("DEC HEX  CHAR NAME"));
        assert!(text.contains("▸   0 0x00 NUL  Null"));
        assert!(text.contains("0x11"));
        assert!(!text.contains("0x12"));

        assert!(text.contains("Decimal   0"));
        assert!(text.contains("Hex       0x00"));
        assert!(text.contains("Octal     000"));
        assert!(text.contains("Binary    00000000"));
        assert!(text.contains("Category  Control"));
        assert!(text.contains("Selected  NUL  Null  0  0x00"));
        assert!(text.contains("gg/G Top/Bottom"));
        assert!(text.contains("PgUp/PgDn Page"));
        assert!(text.contains("Tab Convert"));
        assert!(text.contains("q Quit"));
        assert!(text.contains("█"));
    }

    #[test]
    fn table_navigation_updates_selection_details_and_scroll_position() {
        let mut app = App::new();
        app.handle_key(key(KeyCode::End));

        let text = draw(&mut app, 80, 24).text();
        assert_eq!(app.selected, 127);
        assert!(text.contains("▸ 127 0x7F DEL  Delete"));
        assert!(text.contains("Decimal   127"));
        assert!(text.contains("Hex       0x7F"));
        assert!(text.contains("Octal     177"));
        assert!(text.contains("Binary    01111111"));
        assert!(text.contains("Category  Delete"));
        assert!(text.contains("Selected  DEL  Delete  127  0x7F"));
        assert!(!text.contains("0x00"));

        app.handle_key(key(KeyCode::Home));
        let text = draw(&mut app, 80, 24).text();
        assert_eq!(app.selected, 0);
        assert!(text.contains("▸   0 0x00 NUL  Null"));
        assert!(!text.contains("0x7F"));
    }

    #[test]
    fn vim_gg_and_shift_g_move_the_rendered_table_to_the_ends() {
        let mut app = App::new();
        app.handle_key(key(KeyCode::Char('G')));

        let text = draw(&mut app, 80, 24).text();
        assert_eq!(app.selected, 127);
        assert!(text.contains("▸ 127 0x7F DEL  Delete"));
        assert!(text.contains("Selected  DEL  Delete  127  0x7F"));
        assert!(!text.contains("0x00"));

        app.handle_key(key(KeyCode::Char('g')));
        app.handle_key(key(KeyCode::Char('g')));
        let text = draw(&mut app, 80, 24).text();
        assert_eq!(app.selected, 0);
        assert!(text.contains("▸   0 0x00 NUL  Null"));
        assert!(text.contains("Selected  NUL  Null  0  0x00"));
        assert!(!text.contains("0x7F"));
    }

    #[test]
    fn filter_editing_is_live_and_uses_a_visible_cursor() {
        let mut app = App::new();
        app.handle_key(key(KeyCode::Char('/')));
        type_text(&mut app, "0x4");

        let rendered = draw(&mut app, 80, 24);
        let text = rendered.text();
        assert!(rendered.cursor_visible);
        assert_eq!(rendered.cursor, Position::new(5, 22));
        assert!(text.contains("/ 0x4"));
        assert!(text.contains("16 matches"));
        assert!(text.contains("16 of 128 codes"));
        assert!(text.contains("▸  64 0x40 @    Commercial At"));
        assert!(text.contains("Decimal   64"));
        assert!(text.contains("Hex       0x40"));
        assert!(text.contains("Octal     100"));
        assert!(text.contains("Binary    01000000"));
        assert!(text.contains("Category  Printable"));
        assert!(text.contains("Enter Apply"));
        assert!(text.contains("0x4F"));
        assert!(!text.contains("0x50"));
        assert!(!text.contains("█"));

        app.handle_key(key(KeyCode::Enter));
        let rendered = draw(&mut app, 80, 24);
        let text = rendered.text();
        assert!(!rendered.cursor_visible);
        assert!(text.contains("Filter: 0x4"));
        assert!(text.contains("/ Edit filter"));
        assert!(text.contains("Esc Clear"));
        assert_eq!(app.selected_code(), Some(64));

        app.handle_key(key(KeyCode::Esc));
        let rendered = draw(&mut app, 80, 24);
        let text = rendered.text();
        assert!(!rendered.cursor_visible);
        assert!(text.contains("128 codes"));
        assert!(!text.contains("16 matches"));
        assert_eq!(app.selected_code(), Some(64));
        assert!(text.contains("Selected  @  Commercial At  64  0x40"));
        assert!(text.contains("q Quit"));
    }

    #[test]
    fn empty_filter_shows_a_recoverable_message_in_both_panes() {
        let mut app = App::new();
        app.handle_key(key(KeyCode::Char('/')));
        type_text(&mut app, "zzzz");

        let rendered = draw(&mut app, 80, 24);
        let text = rendered.text();
        assert!(rendered.cursor_visible);
        assert_eq!(rendered.cursor, Position::new(6, 22));
        assert!(text.contains("0 of 128 codes"));
        assert!(text.contains("0 matches"));
        assert!(text.contains("No codes match the filter"));
        assert!(text.contains("Filter: zzzz"));
        assert!(text.contains("Press Esc to clear it"));
        assert!(text.contains("No code selected"));
        assert!(text.contains("Clear the filter to see codes"));
        assert!(!text.contains("▸"));

        app.handle_key(key(KeyCode::Esc));
        let text = draw(&mut app, 80, 24).text();
        assert!(text.contains("128 codes"));
        assert!(!text.contains("No codes match the filter"));
    }

    #[test]
    fn longest_code_name_fits_in_both_panes_at_80_columns() {
        let mut app = App::new();
        app.handle_key(key(KeyCode::Char('/')));
        type_text(&mut app, "block");

        let rendered = draw(&mut app, 80, 24);
        let text = rendered.text();
        assert_eq!(app.visible, vec![23]);
        assert!(text.contains("1 of 128 codes"));
        assert!(text.contains("1 match"));
        assert_eq!(text.matches("End of Transmission Block").count(), 2);
        assert!(text.contains("0x17"));
        assert!(text.contains("ETB"));
        assert!(text.contains("Octal     027"));
        assert!(text.contains("Binary    00010111"));
    }

    #[test]
    fn slash_reopens_an_applied_filter_for_editing() {
        let mut app = App::new();
        app.handle_key(key(KeyCode::Char('/')));
        type_text(&mut app, "tab");
        app.handle_key(key(KeyCode::Enter));
        assert_eq!(app.visible, vec![9, 11]);

        app.handle_key(key(KeyCode::Char('/')));
        assert!(app.filter_active);
        assert_eq!(app.filter_text(), "tab");
        assert_eq!(app.filter.cursor(), 3);

        app.handle_key(key(KeyCode::Backspace));
        app.handle_key(key(KeyCode::Char('s')));
        let rendered = draw(&mut app, 80, 24);
        assert_eq!(app.filter_text(), "tas");
        assert!(rendered.text().contains("0 of 128 codes"));
    }

    #[test]
    fn convert_view_renders_empty_state_live_results_and_the_input_cursor() {
        let mut app = App::new();
        app.handle_key(key(KeyCode::Tab));

        let rendered = draw(&mut app, 80, 24);
        let text = rendered.text();
        assert!(rendered.cursor_visible);
        assert_eq!(rendered.cursor, Position::new(4, 2));
        assert!(text.contains("[Convert]"));
        assert!(!text.contains("[Table]"));
        assert!(text.contains("Live conversion"));
        assert!(text.contains("Type printable ASCII text..."));
        assert!(text.contains("Decimal codes will appear here as you type."));
        assert!(text.contains("0x-prefixed hex codes will appear here as you type."));
        assert!(text.contains("8-bit binary codes will appear here as you type."));
        assert!(text.contains("Start typing to see decimal, 0x hex, and binary codes"));
        assert!(text.contains("Tab/Esc Table"));
        assert!(text.contains("Ctrl+C Quit"));
        let decimal_panel = text.find("┌ Decimal ─").expect("decimal panel title");
        let hex_panel = text.find("┌ Hexadecimal (0x) ─").expect("hex panel title");
        let binary_panel = text.find("┌ Binary ─").expect("binary panel title");
        assert!(decimal_panel < hex_panel && hex_panel < binary_panel);

        type_text(&mut app, "Hi there");
        let rendered = draw(&mut app, 80, 24);
        let text = rendered.text();
        assert!(rendered.cursor_visible);
        assert_eq!(rendered.cursor, Position::new(12, 2));
        assert!(text.contains("> Hi there"));
        assert!(text.contains("72 105 32 116 104 101 114 101"));
        assert!(text.contains("0x48 0x69 0x20 0x74 0x68 0x65 0x72 0x65"));
        assert!(
            text.contains(
                "01001000 01101001 00100000 01110100 01101000 01100101 01110010 01100101"
            )
        );
        assert!(text.contains("8 characters"));
        assert!(!text.contains("appear here"));
        assert!(!text.contains("Start typing"));
    }

    #[test]
    fn convert_input_scrolls_horizontally_and_keeps_the_cursor_visible() {
        let mut app = App::new();
        app.handle_key(key(KeyCode::Tab));
        type_text(&mut app, &"0123456789".repeat(10));

        let rendered = draw(&mut app, 80, 24);
        assert!(rendered.cursor_visible);
        assert_eq!(rendered.cursor, Position::new(77, 2));
        assert!(rendered.lines[2].starts_with("│ > 7890123456789"));
        assert!(!rendered.lines[2].contains("> 0123456789"));

        app.handle_key(key(KeyCode::Home));
        let rendered = draw(&mut app, 80, 24);
        assert_eq!(rendered.cursor, Position::new(4, 2));
        assert!(rendered.lines[2].starts_with("│ > 0123456789012"));

        app.handle_key(key(KeyCode::End));
        let rendered = draw(&mut app, 80, 24);
        assert_eq!(rendered.cursor, Position::new(77, 2));
        assert!(rendered.lines[2].starts_with("│ > 7890123456789"));
    }

    #[test]
    fn convert_view_wraps_scrolls_and_follows_new_input() {
        let mut app = App::new();
        app.handle_key(key(KeyCode::Tab));
        type_text(&mut app, &"Hello, World! ".repeat(12));

        let text = draw(&mut app, 80, 24).text();
        assert_eq!(app.convert_page, 4);
        assert_eq!(app.convert_max_scroll, 17);
        assert_eq!(app.convert_scroll, 17);
        assert!(app.convert_follow);
        assert!(text.contains("168 characters"));
        assert!(text.contains("↑↓ 17/17"));

        // At the bottom every panel shows its own final lines, even though the
        // binary output is much longer than the decimal and hex outputs.
        assert!(text.contains(
            "│ 87 111 114 108 100 33 32 72 101 108 108 111 44 32 87 111 114 108 100 33 32"
        ));
        assert!(text.contains("│ 0x64 0x21 0x20"));
        assert!(
            text.contains(
                "│ 00100000 01010111 01101111 01110010 01101100 01100100 00100001 00100000"
            )
        );
        assert!(!text.contains(
            "│ 0x48 0x65 0x6C 0x6C 0x6F 0x2C 0x20 0x57 0x6F 0x72 0x6C 0x64 0x21 0x20 0x48"
        ));

        app.handle_key(key(KeyCode::PageUp));
        let text = draw(&mut app, 80, 24).text();
        assert_eq!(app.convert_scroll, 13);
        assert!(!app.convert_follow);
        assert!(text.contains("↑↓ 13/17"));
        // Shorter panels stay at their own bottom while binary scrolls up.
        assert!(text.contains("│ 0x64 0x21 0x20"));
        assert!(
            text.contains(
                "│ 01001000 01100101 01101100 01101100 01101111 00101100 00100000 01010111"
            )
        );
        assert!(
            !text.contains(
                "│ 01101100 01100100 00100001 00100000 01001000 01100101 01101100 01101100"
            )
        );

        for _ in 0..4 {
            app.handle_key(key(KeyCode::PageUp));
        }
        let text = draw(&mut app, 80, 24).text();
        assert_eq!(app.convert_scroll, 0);
        assert!(text.contains("↑↓ 0/17"));
        assert!(text.contains(
            "│ 72 101 108 108 111 44 32 87 111 114 108 100 33 32 72 101 108 108 111 44 32"
        ));
        assert!(text.contains(
            "│ 0x48 0x65 0x6C 0x6C 0x6F 0x2C 0x20 0x57 0x6F 0x72 0x6C 0x64 0x21 0x20 0x48"
        ));
        assert!(
            text.contains(
                "│ 01001000 01100101 01101100 01101100 01101111 00101100 00100000 01010111"
            )
        );
        assert!(!text.contains("│ 0x64 0x21 0x20"));

        app.handle_key(key(KeyCode::Char('A')));
        let text = draw(&mut app, 80, 24).text();
        assert_eq!(app.convert_max_scroll, 18);
        assert_eq!(app.convert_scroll, 18);
        assert!(app.convert_follow);
        assert!(text.contains("↑↓ 18/18"));
        assert!(text.contains("│ 0x64 0x21 0x20 0x41"));
        assert!(text.contains("│ 01000001"));
        assert!(!text.contains(
            "│ 0x48 0x65 0x6C 0x6C 0x6F 0x2C 0x20 0x57 0x6F 0x72 0x6C 0x64 0x21 0x20 0x48"
        ));
    }

    #[test]
    fn convert_view_rejects_non_ascii_input_with_a_visible_notice() {
        let mut app = App::new();
        app.handle_key(key(KeyCode::Tab));
        app.handle_key(key(KeyCode::Char('é')));

        let rendered = draw(&mut app, 80, 24);
        let text = rendered.text();
        assert_eq!(app.convert_input.value(), "");
        assert!(text.contains(NOTICE_ASCII_ONLY));
        assert!(text.contains("Type printable ASCII text..."));
        assert_eq!(rendered.cursor, Position::new(4, 2));

        app.handle_key(key(KeyCode::Char('A')));
        let text = draw(&mut app, 80, 24).text();
        assert_eq!(app.convert_input.value(), "A");
        assert!(!text.contains(NOTICE_ASCII_ONLY));
        assert!(text.contains("> A"));
        assert!(text.contains("65"));
        assert!(text.contains("0x41"));
        assert!(text.contains("01000001"));
    }

    #[test]
    fn filter_rejects_non_printable_input_with_a_visible_notice() {
        let mut app = App::new();
        app.handle_key(key(KeyCode::Char('/')));
        type_text(&mut app, "a");
        app.handle_key(key(KeyCode::Char('é')));

        let text = draw(&mut app, 80, 24).text();
        assert_eq!(app.filter_text(), "a");
        assert!(text.contains(NOTICE_PRINTABLE_ONLY));
        assert!(text.contains("Enter Apply"));
    }

    #[test]
    fn tabs_mark_the_active_view_with_brackets() {
        let mut app = App::new();
        let text = draw(&mut app, 80, 24).text();
        assert!(text.contains("[Table]"));
        assert!(text.contains(" Convert "));
        assert!(!text.contains("[Convert]"));

        app.handle_key(key(KeyCode::Tab));
        let text = draw(&mut app, 80, 24).text();
        assert!(text.contains("[Convert]"));
        assert!(text.contains(" Table "));
        assert!(!text.contains("[Table]"));
    }

    #[test]
    fn too_small_terminal_shows_dimensions_instead_of_the_ui() {
        for (width, height) in [(79, 24), (80, 23), (60, 10)] {
            let mut app = App::new();
            let rendered = draw(&mut app, width, height);
            let text = rendered.text();

            assert!(text.contains("Terminal too small"));
            assert!(text.contains(&format!("Current: {width} x {height}")));
            assert!(text.contains("Needs at least: 80 x 24"));
            assert!(text.contains("Resize or press Ctrl+C to quit"));
            assert!(!text.contains("[Table]"));
            assert!(!rendered.cursor_visible);
        }

        let mut app = App::new();
        let text = draw(&mut app, 80, 24).text();
        assert!(!text.contains("Terminal too small"));
        assert!(text.contains("[Table]"));
    }

    #[test]
    fn wrap_tokens_packs_lines_and_splits_oversized_tokens() {
        let tokens: Vec<String> = ["one", "two", "three", "four"]
            .into_iter()
            .map(str::to_owned)
            .collect();

        assert_eq!(
            wrap_tokens(&tokens, 11),
            vec!["one two".to_owned(), "three four".to_owned()]
        );
        assert_eq!(
            wrap_tokens(&tokens, 7),
            vec!["one two".to_owned(), "three".to_owned(), "four".to_owned()]
        );
        assert_eq!(
            wrap_tokens(&tokens, 4),
            vec![
                "one".to_owned(),
                "two".to_owned(),
                "thre".to_owned(),
                "e".to_owned(),
                "four".to_owned()
            ]
        );
        assert!(wrap_tokens(&[], 10).is_empty());
    }

    #[test]
    fn horizontal_scroll_follows_the_cursor_and_clamps_at_the_edges() {
        let mut scroll = 0;
        adjust_horizontal_scroll(&mut scroll, 10, 20, 5);
        assert_eq!(scroll, 6);

        adjust_horizontal_scroll(&mut scroll, 5, 20, 5);
        assert_eq!(scroll, 5);

        adjust_horizontal_scroll(&mut scroll, 6, 20, 5);
        assert_eq!(scroll, 5);

        adjust_horizontal_scroll(&mut scroll, 20, 20, 5);
        assert_eq!(scroll, 16);

        adjust_horizontal_scroll(&mut scroll, 0, 0, 5);
        assert_eq!(scroll, 0);
    }
}
