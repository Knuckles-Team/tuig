//! The terminal of the local work screen: opened once, and always given back as it was.
use crossterm::event::{
    DisableBracketedPaste, DisableMouseCapture, EnableBracketedPaste, EnableMouseCapture,
};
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

fn enable_terminal_input(writer: &mut impl std::io::Write) -> std::io::Result<()> {
    let result = crossterm::execute!(writer, EnableMouseCapture, EnableBracketedPaste);
    if result.is_err() {
        let _ = crossterm::execute!(writer, DisableBracketedPaste, DisableMouseCapture);
    }
    result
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
    if enable_terminal_input(cleanup.output).is_err() {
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

    // spec: TUIG-RUNTIME-R012.1.3
    #[test]
    fn partial_input_setup_disables_paste_and_mouse() {
        #[derive(Default)]
        struct FailPasteOnce {
            bytes: Vec<u8>,
            failed: bool,
        }
        impl std::io::Write for FailPasteOnce {
            fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
                if !self.failed && bytes.windows(5).any(|part| part == b"2004h") {
                    self.failed = true;
                    return Err(std::io::Error::other("paste setup failed"));
                }
                self.bytes.extend_from_slice(bytes);
                Ok(bytes.len())
            }
            fn flush(&mut self) -> std::io::Result<()> {
                Ok(())
            }
        }
        let mut writer = FailPasteOnce::default();
        assert!(super::enable_terminal_input(&mut writer).is_err());
        let output = String::from_utf8(writer.bytes).unwrap();
        assert!(output.contains("?1000h"));
        assert!(output.contains("?2004l"));
        assert!(output.contains("?1000l"));
    }
}
