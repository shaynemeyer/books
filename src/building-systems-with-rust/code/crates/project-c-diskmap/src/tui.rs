//! Live terminal UI for Project C (`diskmap`), reusing Project A's `ratatui`
//! architecture (`Screen` RAII guard + pure testable view model + `TestBackend`).
//!
//! Reads [`ScanEvent`]s non-blockingly via `rx.try_iter()` on each frame while
//! polling keyboard input with a short timeout so the screen stays responsive
//! throughout long directory scans.

#![forbid(unsafe_code)]

use crate::events::{ScanEvent, spawn_scan};
use crate::parallel::DirSummary;
use crate::progress::ProgressSnapshot;
use crate::walk::WalkReport;
use ratatui::crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use ratatui::layout::{Constraint, Layout};
use ratatui::text::Line;
use ratatui::widgets::Paragraph;
use ratatui::{DefaultTerminal, Frame};
use std::collections::BTreeMap;
use std::io;
use std::ops::{Deref, DerefMut};
use std::path::PathBuf;
use std::sync::mpsc::Receiver;
use std::time::Duration;

/// Keys handled by `diskmap`'s interactive screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiskmapKey {
    Up,
    Down,
    Quit,
}

/// Pure, terminal-free view model for live `diskmap` progress (mirroring Project A's `View`).
#[derive(Debug, Default)]
pub struct DiskmapView {
    totals: WalkReport,
    by_dir: BTreeMap<PathBuf, DirSummary>,
    rows: Vec<(PathBuf, DirSummary)>,
    top: usize,
    finished: bool,
    cancelled: bool,
    live: ProgressSnapshot,
    error: Option<String>,
}

impl DiskmapView {
    pub fn new() -> Self {
        Self::default()
    }

    /// Applies one [`ScanEvent`] received from the background scanner channel.
    pub fn apply_event(&mut self, event: ScanEvent) {
        match event {
            ScanEvent::DirCompleted {
                path,
                summary,
                totals,
            } => {
                self.totals = totals;
                self.by_dir.insert(path, summary);
                self.rebuild_rows();
            }
            ScanEvent::Finished(report) => {
                self.totals = report.report;
                self.by_dir = report.per_dir;
                self.finished = true;
                self.rebuild_rows();
            }
            ScanEvent::Cancelled(report) => {
                self.totals = report.report;
                self.by_dir = report.per_dir;
                self.cancelled = true;
                self.finished = true;
                self.rebuild_rows();
            }
            ScanEvent::Failed(message) => {
                self.error = Some(message);
                self.finished = true;
            }
        }
    }

    /// Updates the lock-free atomic telemetry snapshot shown in the header.
    pub fn set_live_progress(&mut self, snapshot: ProgressSnapshot) {
        self.live = snapshot;
    }

    /// Drains all currently queued scanner events without blocking the UI thread.
    pub fn drain_events(&mut self, rx: &Receiver<ScanEvent>) -> usize {
        let mut count = 0;
        for event in rx.try_iter() {
            self.apply_event(event);
            count += 1;
        }
        count
    }

    /// Handles a key press for a list viewport of `height` rows; returns `false` on quit.
    pub fn press(&mut self, key: DiskmapKey, height: usize) -> bool {
        match key {
            DiskmapKey::Up => self.top = self.top.saturating_sub(1),
            DiskmapKey::Down => self.top += 1,
            DiskmapKey::Quit => return false,
        }
        self.top = self.top.min(self.rows.len().saturating_sub(height));
        true
    }

    /// Directories currently visible in the viewport, sorted largest deduplicated bytes first.
    pub fn visible(&self, height: usize) -> &[(PathBuf, DirSummary)] {
        let end = (self.top + height).min(self.rows.len());
        &self.rows[self.top..end]
    }

    pub fn is_finished(&self) -> bool {
        self.finished
    }

    pub fn error(&self) -> Option<&str> {
        self.error.as_deref()
    }

    pub fn header(&self) -> String {
        let state = if self.error.is_some() {
            "Error"
        } else if self.cancelled {
            "Cancelled"
        } else if self.finished {
            "Done"
        } else {
            "Scanning..."
        };
        let files = self.totals.files.max(self.live.files_scanned);
        let dirs = self.by_dir.len().max(self.live.dirs_scanned as usize);
        let logical = self.totals.logical_bytes.max(self.live.bytes_scanned);
        format!(
            "diskmap [{state}]  files: {files}  dirs: {dirs}  logical: {logical} B  dedup: {} B",
            self.totals.deduplicated_physical_bytes,
        )
    }

    fn rebuild_rows(&mut self) {
        self.rows = self
            .by_dir
            .iter()
            .map(|(p, s)| (p.clone(), s.clone()))
            .collect();
        self.rows.sort_by(|a, b| {
            b.1.deduplicated_physical_bytes
                .cmp(&a.1.deduplicated_physical_bytes)
                .then_with(|| a.0.cmp(&b.0))
        });
    }
}

/// Terminal RAII guard copied from Project A's `textkit`: restores the terminal even on panic.
struct Screen(DefaultTerminal);

impl Screen {
    fn new() -> io::Result<Self> {
        ratatui::try_init().map(Self)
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

fn to_key(key: KeyEvent) -> Option<DiskmapKey> {
    if key.kind != KeyEventKind::Press {
        return None;
    }
    match key.code {
        KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
            Some(DiskmapKey::Quit)
        }
        KeyCode::Char('q') | KeyCode::Esc => Some(DiskmapKey::Quit),
        KeyCode::Up | KeyCode::Char('k') => Some(DiskmapKey::Up),
        KeyCode::Down | KeyCode::Char('j') => Some(DiskmapKey::Down),
        _ => None,
    }
}

/// Renders the live `diskmap` screen and returns the list viewport height.
pub fn draw(frame: &mut Frame, view: &DiskmapView) -> usize {
    let [header, list, footer] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Fill(1),
        Constraint::Length(1),
    ])
    .areas(frame.area());

    let height = usize::from(list.height);
    let lines: Vec<Line> = if let Some(err) = view.error() {
        vec![Line::from(format!("scan error: {err}"))]
    } else {
        view.visible(height)
            .iter()
            .map(|(path, summary)| {
                Line::from(format!(
                    "{:>10} B  ({:>4} files)  {}",
                    summary.deduplicated_physical_bytes,
                    summary.files,
                    path.display()
                ))
            })
            .collect()
    };

    frame.render_widget(Line::from(view.header()), header);
    frame.render_widget(Paragraph::new(lines), list);
    frame.render_widget(Line::from("Up/Down: scroll, q or Esc: quit"), footer);
    height
}

/// Runs the interactive live-scanning TUI for `root` using `workers` background threads.
pub fn run_tui(root: PathBuf, workers: usize) -> io::Result<()> {
    let mut screen = Screen::new()?;
    let (rx, handle) = spawn_scan(root, workers)?;
    let mut view = DiskmapView::new();

    let result = loop {
        view.set_live_progress(handle.control().snapshot());
        view.drain_events(&rx);
        let mut height = 0;
        if let Err(err) = screen.draw(|frame| height = draw(frame, &view)) {
            break Err(err);
        }

        // Poll terminal input briefly so new scan events repaint every ~50 ms.
        match event::poll(Duration::from_millis(50)) {
            Ok(true) => match event::read() {
                Ok(Event::Key(key)) => {
                    if let Some(k) = to_key(key)
                        && !view.press(k, height)
                    {
                        break Ok(());
                    }
                }
                Ok(_) => {}
                Err(err) => break Err(err),
            },
            Ok(false) => {}
            Err(err) => break Err(err),
        }
    };

    // Flip the atomic cancellation flag first so workers abort mid-directory in
    // microseconds, drop `rx` so any blocked send unblocks immediately, then join.
    handle.cancel();
    drop(rx);
    let _ = handle.join();
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;
    use std::fs;
    use std::sync::atomic::{AtomicU64, Ordering};

    static COUNTER: AtomicU64 = AtomicU64::new(0);

    fn temp_dir(label: &str) -> PathBuf {
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir().join(format!("diskmap-tui-{label}-{}-{n}", std::process::id()))
    }

    #[test]
    fn tui_view_drains_live_scan_channel_and_renders_with_test_backend() {
        let root = temp_dir("render");
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("big")).unwrap();
        fs::create_dir_all(root.join("small")).unwrap();
        fs::write(root.join("big/data.bin"), vec![0xAA_u8; 32_768]).unwrap();
        fs::write(root.join("small/note.bin"), vec![0xBB_u8; 4_096]).unwrap();

        let (rx, handle) = spawn_scan(root.clone(), 2).unwrap();
        let mut view = DiskmapView::new();
        for event in rx {
            view.apply_event(event);
        }
        handle.join().unwrap();

        assert!(view.is_finished());
        assert!(view.error().is_none());
        assert!(view.header().contains("Done"));
        assert!(view.header().contains("files: 2"));

        // Largest directory (`big`) is sorted first.
        let rows = view.visible(10);
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[0].0, root.join("big"));

        // Render into a headless ratatui TestBackend buffer (exact Project A pattern).
        let mut terminal = Terminal::new(TestBackend::new(80, 5)).unwrap();
        let mut height = 0;
        terminal.draw(|frame| height = draw(frame, &view)).unwrap();
        assert_eq!(height, 3);

        let buffer = terminal.backend().buffer();
        let first_line: String = (0..80).map(|x| buffer[(x, 0)].symbol()).collect();
        assert!(first_line.contains("diskmap [Done]"));

        assert!(!view.press(DiskmapKey::Quit, height));
        fs::remove_dir_all(&root).unwrap();
    }
}
