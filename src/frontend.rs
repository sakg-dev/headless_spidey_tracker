use std::io::{ self, Write };
use crossterm::{ terminal, QueueableCommand, cursor };

pub struct Frontend {
    stdout: io::Stdout,
    width: u16,
    height: u16,
    columns: u16,
    rows: u16
}

impl Frontend {
    pub fn new() -> Self {
        let terminal::WindowSize{ width, height, rows, columns } = terminal::window_size().unwrap();
        let stdout = io::stdout();
        Frontend {
            stdout: stdout,
            width: width,
            height: height,
            columns: columns,
            rows: rows
        }
    }

    fn flush(&mut self) {
        self.stdout.flush();
    }

    pub fn init(&mut self) {
        terminal::enable_raw_mode();
        self.stdout.queue(cursor::Hide).unwrap();
        self.flush();
    }

    pub fn close(&mut self) {
        terminal::disable_raw_mode();
        self.stdout.queue(cursor::MoveTo(0, 0)).unwrap();
        self.stdout.queue(terminal::Clear(terminal::ClearType::All)).unwrap();
        self.stdout.queue(cursor::Show).unwrap();
        self.flush();
    }
}
