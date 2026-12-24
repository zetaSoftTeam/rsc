//! The thread of a tab: it owns the tab's port, opens it, reads it, writes to it and closes it,
//! as the window's commands say.

use std::collections::VecDeque;
use std::io::ErrorKind;
use std::sync::mpsc::{Receiver, Sender, TryRecvError};

use super::{Command, Event, FILE_PIECE, Ports, READ_TIMEOUT, Transport};

pub(super) struct Worker<P, W> {
    pub(super) ports: P,
    pub(super) out: Sender<Event>,
    pub(super) wake: W,
    pub(super) port: Option<Box<dyn Transport>>,
    /// The file going out, if one is.
    pub(super) file: Option<Outgoing>,
    /// What came to send while the file goes: sent after it, in the order it came.
    pub(super) behind: VecDeque<Command>,
}

/// A file being sent: its bytes, how many have gone, and the last tenth told.
pub(super) struct Outgoing {
    bytes: Vec<u8>,
    sent: usize,
    told: usize,
}

impl<P: Ports, W: Fn()> Worker<P, W> {
    pub(super) fn run(mut self, inbox: Receiver<Command>) {
        loop {
            // An open port is read between two looks at the commands; with none, the thread sleeps
            // until a command comes. Either way the window's end going away ends the thread, and
            // with it the port and the file it was sending.
            let command = if self.port.is_some() {
                match inbox.try_recv() {
                    Ok(command) => Some(command),
                    Err(TryRecvError::Empty) => None,
                    Err(TryRecvError::Disconnected) => return,
                }
            } else {
                match inbox.recv() {
                    Ok(command) => Some(command),
                    Err(_) => return,
                }
            };
            if let Some(command) = command {
                self.handle(command);
            }
            // One piece of the file at most, then the port is read: the commands are looked at
            // again between two pieces, and what the device says meanwhile is not held back.
            self.send_piece();
            self.read();
        }
    }

    fn emit(&self, event: Event) {
        #[expect(clippy::let_underscore_must_use, reason = "the window may be gone: nobody to tell")]
        let _ = self.out.send(event);
        (self.wake)();
    }

    fn handle(&mut self, command: Command) {
        match command {
            Command::Open { port, link } => {
                self.close(None);
                match self.ports.open(&port, &link) {
                    Ok(transport) => {
                        self.port = Some(transport);
                        self.emit(Event::Opened { port, link });
                    }
                    Err(error) => self.emit(Event::Refused { port, error }),
                }
            }
            Command::Close => self.close(None),
            command @ (Command::Send(_) | Command::SendFile(_)) if self.file.is_some() => self.behind.push_back(command),
            Command::Send(bytes) => {
                let Some(port) = &mut self.port else {
                    return;
                };
                if let Err(error) = port.write_all(&bytes) {
                    self.close(Some(error.to_string()));
                }
            }
            Command::SendFile(bytes) if self.port.is_none() => self.emit(Event::FileStopped { sent: 0, total: bytes.len() }),
            Command::SendFile(bytes) if bytes.is_empty() => self.emit(Event::FileProgress { sent: 0, total: 0 }),
            Command::SendFile(bytes) => self.file = Some(Outgoing { bytes, sent: 0, told: 0 }),
        }
    }

    /// The next piece of the file, if one is going; at its end, what waited behind it.
    fn send_piece(&mut self) {
        let (Some(file), Some(port)) = (&mut self.file, &mut self.port) else {
            return;
        };
        let end = (file.sent + FILE_PIECE).min(file.bytes.len());
        if let Err(error) = port.write_all(&file.bytes[file.sent..end]) {
            self.close(Some(error.to_string()));
            return;
        }
        file.sent = end;
        let (sent, total) = (file.sent, file.bytes.len());
        let tenth = sent * 10 / total;
        if tenth > file.told {
            file.told = tenth;
            self.emit(Event::FileProgress { sent, total });
        }
        if sent == total {
            self.file = None;
            while self.file.is_none() && self.port.is_some() {
                let Some(command) = self.behind.pop_front() else {
                    break;
                };
                self.handle(command);
            }
        }
    }

    /// The port closed, as asked or lost, with the file it was sending and what waited behind it.
    fn close(&mut self, why: Option<String>) {
        if let Some(file) = self.file.take() {
            self.emit(Event::FileStopped { sent: file.sent, total: file.bytes.len() });
        }
        self.behind.clear();
        if self.port.take().is_some() {
            self.emit(Event::Closed(why));
        }
    }

    fn read(&mut self) {
        let Some(port) = &mut self.port else {
            return;
        };
        let mut buffer = [0u8; 4096];
        match port.read(&mut buffer) {
            // Nothing, and at once: without a pause the thread would spin.
            Ok(0) => std::thread::sleep(READ_TIMEOUT),
            Ok(count) => self.emit(Event::Data(buffer[..count].to_vec())),
            Err(error) if matches!(error.kind(), ErrorKind::TimedOut | ErrorKind::WouldBlock | ErrorKind::Interrupted) => {}
            // Unplugged, most of the time.
            Err(error) => self.close(Some(error.to_string())),
        }
    }
}
