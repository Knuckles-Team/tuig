//! The terminal of the local work screen: opened once, and always given back as it was.
use crossterm::event::{DisableBracketedPaste, DisableMouseCapture};
use ratatui::backend::CrosstermBackend;
use std::cell::Cell;
use std::io::Write;
use std::rc::Rc;

pub(super) struct TerminalOutput<W: Write> {
    writer: Option<std::io::BufWriter<W>>,
    cleanup: Rc<Cell<bool>>,
}

impl<W: Write> Write for TerminalOutput<W> {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        if self.cleanup.get() {
            Ok(bytes.len())
        } else {
            self.writer
                .as_mut()
                .expect("output owned until drop")
                .write(bytes)
        }
    }

    fn flush(&mut self) -> std::io::Result<()> {
        if self.cleanup.get() {
            Ok(())
        } else {
            self.writer
                .as_mut()
                .expect("output owned until drop")
                .flush()
        }
    }
}

impl<W: Write> Drop for TerminalOutput<W> {
    fn drop(&mut self) {
        // Do not replay a partially written frame after leaving the alternate screen.
        if let Some(writer) = self.writer.take() {
            let _ = writer.into_parts();
        }
    }
}

fn restore_terminal(output: &mut impl Write) {
    let _ = crossterm::terminal::disable_raw_mode();
    let _ = crossterm::execute!(
        output,
        DisableBracketedPaste,
        DisableMouseCapture,
        crossterm::terminal::LeaveAlternateScreen,
        crossterm::cursor::Show
    );
}

pub(super) struct TerminalCleanup<W: Write> {
    output: W,
    cleanup: Rc<Cell<bool>>,
}

impl<W: Write> Drop for TerminalCleanup<W> {
    fn drop(&mut self) {
        self.cleanup.set(true);
        restore_terminal(&mut self.output);
    }
}

pub(super) struct LocalTerminal<'a> {
    pub(super) terminal: ratatui::Terminal<CrosstermBackend<TerminalOutput<std::fs::File>>>,
    pub(super) cleanup: TerminalCleanup<&'a mut std::fs::File>,
}

/// Open the alternate screen and terminal input for the local session.
pub(super) fn setup_terminal<'a>(
    output: &'a mut std::fs::File,
) -> Result<LocalTerminal<'a>, &'static str> {
    let cleanup = Rc::new(Cell::new(false));
    let initialized = (|| {
        crossterm::terminal::enable_raw_mode()?;
        crossterm::execute!(output, crossterm::terminal::EnterAlternateScreen)?;
        ratatui::Terminal::new(CrosstermBackend::new(TerminalOutput {
            writer: Some(std::io::BufWriter::with_capacity(
                64 * 1024,
                output.try_clone()?,
            )),
            cleanup: Rc::clone(&cleanup),
        }))
    })();
    let terminal = match initialized {
        Ok(terminal) => terminal,
        Err(_) => {
            restore_terminal(output);
            return Err("Cannot initialize local terminal");
        }
    };
    let cleanup = TerminalCleanup { output, cleanup };
    if crate::enable_terminal_input(cleanup.output).is_err() {
        return Err("Cannot enable terminal input");
    }
    Ok(LocalTerminal { terminal, cleanup })
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: TUIG-RUNTIME-R011.14
    #[test]
    fn terminal_cleanup_runs_during_unwinding() {
        let cleanup = Rc::new(Cell::new(false));
        let mut output = Vec::new();
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let _guard = TerminalCleanup {
                output: &mut output,
                cleanup: Rc::clone(&cleanup),
            };
            panic!("interrupted UI");
        }));
        assert!(result.is_err());
        assert!(cleanup.get());
        assert!(output.windows(6).any(|bytes| bytes == b"\x1b[?25h"));
    }

    // spec: TUIG-RUNTIME-R011.14
    #[test]
    fn terminal_output_only_ignores_errors_during_cleanup() {
        struct Blocked;
        impl Write for Blocked {
            fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
                Err(std::io::ErrorKind::WouldBlock.into())
            }
            fn flush(&mut self) -> std::io::Result<()> {
                Err(std::io::ErrorKind::WouldBlock.into())
            }
        }
        let mut output = TerminalOutput {
            writer: Some(std::io::BufWriter::with_capacity(1, Blocked)),
            cleanup: Rc::new(Cell::new(false)),
        };
        assert!(output.write_all(b"frame").is_err());
        assert!(output.flush().is_err());
        output.cleanup.set(true);
        assert!(output.write_all(b"cursor restoration").is_ok());
        assert!(output.flush().is_ok());
    }
}
