use std::{
    io::{self, Stdout, Write},
    time::Duration
};
use crossterm::{
    event::{self, KeyCode, Event},
    terminal::{self, WindowSize},
    QueueableCommand,
    cursor,
    style::{self, Stylize}
};
use crate::{map, buffer, pins};

pub struct Frontend {
    pub width: u16,
    pub height: u16,
    pub columns: u16,
    pub rows: u16,
    pub stdout: Stdout,
    pub mode: u32 // mode as in where focusing atm - map:0, panel:1
}

pub struct MapChanges {
    pub coord: Option<(f32, f32)>,
    pub zoom: Option<u32>
}

pub struct PinChanges {
    pub hovered_pin: Option<String>,
    pub selected_pin: Option<String>
}

pub struct TextSelection {
    pub start_coord: Option<(u16, u16)>, // col, row
    pub end_coord  : Option<(u16, u16)>
}

pub enum Changes {
    Map(MapChanges),
    Pin(PinChanges),
    TextSelection(TextSelection)
}

pub enum ChangesType {
    Change(Changes),
    Back,
    None,
    Quit
}

impl Frontend {
    pub fn new() -> Self {
        let WindowSize {width, height, rows, columns} = terminal::window_size().unwrap();
        let stdout = io::stdout();

        Frontend {
            width: width,
            height: height,
            columns: columns,
            rows: rows,
            stdout: stdout,
            mode: 0,
            text_selection: TextSelection { start_coord: None, end_coord: None }
        }
    }

    pub fn init(&mut self) {
        terminal::enable_raw_mode().unwrap();
        self.stdout.queue(cursor::Hide).unwrap()
            .queue(event::EnableMouseCapture).unwrap()
            .queue(terminal::SetTitle("Headless Spidey Tracker")).unwrap();
        self.flush();
    }

    pub fn on_event(&self, max_zoom: u32, map: &map::Map, spidey_pins: &pins::Pins) -> ChangesType {
        if event::poll(Duration::from_millis(100)).unwrap() {
            if self.mode == 0 { // Main mode
                let mut map_changes = MapChanges {
                    coord: None,
                    zoom: None
                };

                let mut pin_changes = PinChanges {
                    hovered_pin: None,
                    selected_pin: None
                };

                let mut quit = false;

                let move_by = ((max_zoom + 1) - map.zoom) as f32 / 5.0;

                match event::read().unwrap() {
                    Event::Key(event) => match event.code {
                        KeyCode::Up    | KeyCode::Char('k') => map_changes.coord = Some((map.lat + move_by, map.lon)),
                        KeyCode::Down  | KeyCode::Char('j') => map_changes.coord = Some((map.lat - move_by, map.lon)),
                        KeyCode::Left  | KeyCode::Char('h') => map_changes.coord = Some((map.lat, map.lon - move_by)),
                        KeyCode::Right | KeyCode::Char('l') => map_changes.coord = Some((map.lat, map.lon + move_by)),
                        KeyCode::Char('a') => map_changes.zoom = Some(map.zoom + 1),
                        KeyCode::Char('z') => map_changes.zoom = Some(map.zoom - 1),

                        KeyCode::Tab   => pin_changes.hovered_pin  = spidey_pins.increament_hovered_pin_id(),
                        KeyCode::Enter => if spidey_pins.hovered_pin_id.is_some() {pin_changes.selected_pin = spidey_pins.hovered_pin_id.clone()},

                        KeyCode::Char('q') => quit = true,
                        _ => ()
                    },
                    _ => ()
                };

                if map_changes.coord.is_some() | map_changes.zoom.is_some() {
                    ChangesType::Change(Changes::Map(map_changes))
                } else if pin_changes.hovered_pin.is_some() | pin_changes.selected_pin.is_some() {
                    ChangesType::Change(Changes::Pin(pin_changes))
                } else if quit {
                    ChangesType::Quit
                } else {
                    ChangesType::None
                }
            } else if self.mode == 1 { // Panel Mode
                let mut pin_changes = PinChanges {
                    hovered_pin: None,
                    selected_pin: None
                };

                let mut quit = false;
                let mut back = false;

                match event::read().unwrap() {
                    Event::Key(event) => match event.code {
                        KeyCode::Up    | KeyCode::Char('k') => pin_changes.hovered_pin = Some(String::from("up")),
                        KeyCode::Down  | KeyCode::Char('j') => pin_changes.hovered_pin = Some(String::from("down")),
                        KeyCode::Enter => pin_changes.selected_pin = Some(String::from("")), // js sending signal
                        KeyCode::Esc       => back = true,
                        KeyCode::Char('q') => quit = true,
                        _ => ()
                    },
                    Event::Mouse(event) => {
                        if let event::MouseEventKind::Drag(md) = event.kind {
                            if md == event::MouseButton::Left {
                                self.text_selection.start_coord = Some((event.column, event.row));
                            }
                        }
                        if let event::MouseEventKind::Up(md) = event.kind {
                            if md == event::MouseButton::Left && self.text_selection.start_coord.is_some() {
                                self.text_selection.end_coord = Some((event.column, event.row));
                            }
                        }
                    },
                    _ => ()
                }

                if pin_changes.hovered_pin.is_some() || pin_changes.selected_pin.is_some() {
                    ChangesType::Change(Changes::Pin(pin_changes))
                } else if self.text_selection.start_coord.is_some() {
                    ChangesType::Change(Changes::TextSelection(self.text_selection))
                } else if back == true {
                    ChangesType::Back
                } else if quit == true {
                    ChangesType::Quit
                } else {
                    ChangesType::None
                }
            } else { // Scary Mode - harder to escape than vim
                ChangesType::None
            }
        } else {
            ChangesType::None
        }
    }

    pub fn recalculate_window_size(&mut self) {
        let WindowSize {width, height, rows, columns} = terminal::window_size().unwrap();
        self.width = width;
        self.height = height;
        self.rows = rows;
        self.columns = columns;
    }

    pub fn render_buffer(&mut self, buffer: &Vec<buffer::TerminalVal>) {
        for term_val in buffer {
            let (x, y) = term_val.coord;
            let (r, g, b) = term_val.color;
            let color = style::Color::Rgb{ r: r, g: g, b: b };

            self.stdout.queue(cursor::MoveTo(x as u16, y as u16)).unwrap();

            if term_val.highlight {
                self.stdout.queue(style::PrintStyledContent(term_val.value.with(color).on(style::Color::Yellow))).unwrap();
            } else {
                self.stdout.queue(style::PrintStyledContent(term_val.value.with(color))).unwrap();
            }
        }
    }

    pub fn clear(&mut self) {
        self.stdout.queue(terminal::Clear(terminal::ClearType::All)).unwrap();
    }

    pub fn flush(&mut self) {
        self.stdout.flush().unwrap();
    }

    pub fn close(&mut self) {
        self.stdout.queue(cursor::MoveTo(0,0)).unwrap();
        self.stdout.queue(cursor::Show).unwrap();
        self.stdout.queue(event::DisableMouseCapture).unwrap();
        self.stdout.flush().unwrap();
        self.stdout.queue(terminal::Clear(terminal::ClearType::All)).unwrap();
        terminal::disable_raw_mode().unwrap();
    }
}

