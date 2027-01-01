mod app;
mod render;

use std::io::{self, stdout};

use ratatui::crossterm::{
    cursor::Show,
    event::{self, Event},
    execute,
};

/// Run the full-screen UI until the user quits or an I/O error occurs.
///
/// The terminal is restored after both normal exits and errors. Ratatui's
/// panic hook restores it if the UI panics.
pub(crate) fn run() -> io::Result<()> {
    let mut terminal = ratatui::try_init()?;
    let outcome = run_event_loop(&mut terminal);
    let restored = restore_terminal();
    outcome.and(restored)
}

fn run_event_loop(terminal: &mut ratatui::DefaultTerminal) -> io::Result<()> {
    let mut app = app::App::new();

    loop {
        terminal.draw(|frame| render::render(frame, &mut app))?;

        match event::read()? {
            Event::Key(key) => app.handle_key(key),
            Event::Resize(_, _) => {}
            _ => {}
        }

        if app.should_quit {
            return Ok(());
        }
    }
}

fn restore_terminal() -> io::Result<()> {
    let restore = ratatui::try_restore();
    let show_cursor = execute!(stdout(), Show);
    restore?;
    show_cursor?;
    Ok(())
}
