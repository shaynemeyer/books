//! The interactive screen of `textkit tui FILE`.

use std::io;
use std::ops::{Deref, DerefMut};

use ratatui::crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use ratatui::layout::{Constraint, Layout};
use ratatui::text::Line;
use ratatui::widgets::Paragraph;
use ratatui::{DefaultTerminal, Frame};
use textkit::{Key, View};

/// The terminal, set up for the screen, and restored when dropped.
struct Screen(DefaultTerminal);

impl Screen {
    /// Switches the terminal to raw mode and the alternate screen.
    fn new() -> io::Result<Screen> {
        ratatui::try_init().map(Screen)
    }
}

impl Deref for Screen {
    type Target = DefaultTerminal;

    fn deref(&self) -> &DefaultTerminal {
        &self.0
    }
}

impl DerefMut for Screen {
    fn deref_mut(&mut self) -> &mut DefaultTerminal {
        &mut self.0
    }
}

impl Drop for Screen {
    fn drop(&mut self) {
        ratatui::restore();
    }
}

/// Shows `input` until the user leaves with Esc or Ctrl+C.
pub fn show(input: &str) -> io::Result<()> {
    let mut screen = Screen::new()?;
    let mut view = View::new(input);
    loop {
        let mut height = 0;
        screen.draw(|frame| height = draw(frame, &view))?;
        if let Event::Key(key) = event::read()?
            && let Some(key) = to_key(key)
            && !view.press(key, height)
        {
            return Ok(());
        }
    }
}

/// Turns a key press into a `Key`, and ignores releases and other keys.
fn to_key(key: KeyEvent) -> Option<Key> {
    if key.kind != KeyEventKind::Press {
        return None;
    }
    match key.code {
        KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => Some(Key::Quit),
        KeyCode::Char(c) => Some(Key::Char(c)),
        KeyCode::Backspace => Some(Key::Backspace),
        KeyCode::Up => Some(Key::Up),
        KeyCode::Down => Some(Key::Down),
        KeyCode::PageUp => Some(Key::PageUp),
        KeyCode::PageDown => Some(Key::PageDown),
        KeyCode::Esc => Some(Key::Quit),
        _ => None,
    }
}

/// Draws the screen, and returns how many lines the list has room for.
fn draw(frame: &mut Frame, view: &View) -> usize {
    let [filter, list, status] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Fill(1),
        Constraint::Length(1),
    ])
    .areas(frame.area());
    let height = usize::from(list.height);
    let lines: Vec<Line> = view
        .visible(height)
        .iter()
        .map(|found| Line::from(format!("{:>6}  {}", found.line_number, found.line)))
        .collect();
    frame.render_widget(Line::from(format!("filter: {}", view.filter())), filter);
    frame.render_widget(Paragraph::new(lines), list);
    frame.render_widget(
        Line::from(format!("{}, Esc to quit", view.status())),
        status,
    );
    height
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;

    const LOG: &str = "INFO ready\nERROR disk full\nINFO disk ok\nERROR timeout";

    fn render(view: &View) -> (Terminal<TestBackend>, usize) {
        let mut terminal = Terminal::new(TestBackend::new(30, 5)).unwrap();
        let mut height = 0;
        terminal.draw(|frame| height = draw(frame, view)).unwrap();
        (terminal, height)
    }

    #[test]
    fn the_screen_shows_the_filter_the_lines_and_the_counts() {
        let mut view = View::new(LOG);
        for c in "ERROR".chars() {
            view.press(Key::Char(c), 3);
        }
        let (terminal, height) = render(&view);
        assert_eq!(height, 3);
        terminal.backend().assert_buffer_lines([
            "filter: ERROR                 ",
            "     2  ERROR disk full       ",
            "     4  ERROR timeout         ",
            "                              ",
            "2 of 4 lines, Esc to quit     ",
        ]);
    }

    #[test]
    fn only_key_presses_count() {
        let press = KeyEvent::new(KeyCode::Char('e'), KeyModifiers::NONE);
        assert_eq!(to_key(press), Some(Key::Char('e')));
        let release = KeyEvent::new_with_kind(
            KeyCode::Char('e'),
            KeyModifiers::NONE,
            KeyEventKind::Release,
        );
        assert_eq!(to_key(release), None);
    }

    #[test]
    fn esc_and_ctrl_c_quit() {
        let esc = KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE);
        let ctrl_c = KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL);
        assert_eq!(to_key(esc), Some(Key::Quit));
        assert_eq!(to_key(ctrl_c), Some(Key::Quit));
        assert_eq!(
            to_key(KeyEvent::new(KeyCode::F(1), KeyModifiers::NONE)),
            None
        );
    }
}
