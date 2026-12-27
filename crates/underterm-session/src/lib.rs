//! PTY-backed child process lifecycle for terminal sessions.
//!
//! The crate owns the pseudoterminal master and child process. It does not
//! depend on a window system or renderer, so it can be tested independently.

use std::io::{self, Read, Write};

use portable_pty::{Child, CommandBuilder, MasterPty, PtySize, native_pty_system};

/// Errors produced while creating or controlling a PTY session.
#[derive(Debug)]
pub enum SessionError {
    Io(io::Error),
    Pty(String),
}

impl std::fmt::Display for SessionError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(error) => write!(formatter, "PTY I/O error: {error}"),
            Self::Pty(error) => write!(formatter, "PTY error: {error}"),
        }
    }
}

impl std::error::Error for SessionError {}

impl From<io::Error> for SessionError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

/// A running child process connected to a pseudoterminal.
pub struct PtySession {
    master: Box<dyn MasterPty + Send>,
    reader: Box<dyn Read + Send>,
    writer: Box<dyn Write + Send>,
    child: Box<dyn Child + Send + Sync>,
}

impl PtySession {
    /// Spawn a command in a fresh PTY.
    ///
    /// The caller controls the event loop and can read output, write input,
    /// resize the terminal and poll or wait for child termination.
    pub fn spawn(
        program: &str,
        args: &[String],
        columns: u16,
        rows: u16,
    ) -> Result<Self, SessionError> {
        if columns == 0 || rows == 0 {
            return Err(SessionError::Pty(
                "terminal dimensions must be greater than zero".to_owned(),
            ));
        }

        let pty_system = native_pty_system();
        let pair = pty_system
            .openpty(PtySize {
                rows,
                cols: columns,
                pixel_width: 0,
                pixel_height: 0,
            })
            .map_err(|error| SessionError::Pty(error.to_string()))?;

        let mut command = CommandBuilder::new(program);
        command.args(args);
        command.env("TERM", "underterm-256color");
        command.env("COLORTERM", "truecolor");
        command.env("TERM_PROGRAM", "underterm");

        let child = pair
            .slave
            .spawn_command(command)
            .map_err(|error| SessionError::Pty(error.to_string()))?;
        drop(pair.slave);

        let reader = pair
            .master
            .try_clone_reader()
            .map_err(|error| SessionError::Pty(error.to_string()))?;
        let writer = pair
            .master
            .take_writer()
            .map_err(|error| SessionError::Pty(error.to_string()))?;

        Ok(Self {
            master: pair.master,
            reader,
            writer,
            child,
        })
    }

    /// Read bytes emitted by the child process.
    pub fn read(&mut self, buffer: &mut [u8]) -> Result<usize, SessionError> {
        self.reader.read(buffer).map_err(SessionError::Io)
    }

    /// Write input bytes to the child process.
    pub fn write_all(&mut self, bytes: &[u8]) -> Result<(), SessionError> {
        self.writer.write_all(bytes).map_err(SessionError::Io)?;
        self.writer.flush().map_err(SessionError::Io)
    }

    /// Update the PTY dimensions after a window resize.
    pub fn resize(&self, columns: u16, rows: u16) -> Result<(), SessionError> {
        if columns == 0 || rows == 0 {
            return Err(SessionError::Pty(
                "terminal dimensions must be greater than zero".to_owned(),
            ));
        }

        self.master
            .resize(PtySize {
                rows,
                cols: columns,
                pixel_width: 0,
                pixel_height: 0,
            })
            .map_err(|error| SessionError::Pty(error.to_string()))
    }

    /// Poll the child process. Returns None while it is still running.
    pub fn try_wait(&mut self) -> Result<Option<portable_pty::ExitStatus>, SessionError> {
        self.child
            .try_wait()
            .map_err(|error| SessionError::Pty(error.to_string()))
    }

    /// Wait for the child process to exit.
    pub fn wait(&mut self) -> Result<portable_pty::ExitStatus, SessionError> {
        self.child
            .wait()
            .map_err(|error| SessionError::Pty(error.to_string()))
    }

    /// Send a termination signal using the PTY backend's child abstraction.
    pub fn kill(&mut self) -> Result<(), SessionError> {
        self.child
            .kill()
            .map_err(|error| SessionError::Pty(error.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(unix)]
    #[test]
    fn child_output_is_read_from_pty() {
        let mut session = PtySession::spawn(
            "/bin/sh",
            &["-c".to_owned(), "printf underterm-pty-ok".to_owned()],
            80,
            24,
        )
        .unwrap();

        let mut output = Vec::new();
        let mut buffer = [0_u8; 128];
        loop {
            match session.read(&mut buffer) {
                Ok(0) => break,
                Ok(count) => output.extend_from_slice(&buffer[..count]),
                Err(error) => {
                    // PTY masters commonly report EIO after the child closes.
                    if matches!(&error, SessionError::Io(io_error) if io_error.raw_os_error() == Some(5))
                    {
                        break;
                    }
                    panic!("unexpected PTY read error: {error}");
                }
            }
        }

        let _ = session.wait();
        assert!(String::from_utf8_lossy(&output).contains("underterm-pty-ok"));
    }

    #[test]
    fn rejects_zero_dimensions() {
        let result = PtySession::spawn("sh", &[], 0, 24);
        assert!(result.is_err());
    }
}
