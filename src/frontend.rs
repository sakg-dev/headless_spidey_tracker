use std::{
    io::{self, Stdout, Write},
    time::Duration
};
use crossterm::{
    event::{self, KeyCode, read, poll, Event},
    terminal::{self, WindowSize},
    QueueableCommand,
    cursor,
    style::{self, Stylize},
    clipboard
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

pub enum Drag {
    Dragging((u16, u16), (u16, u16)),
    Dragged((u16, u16), (u16, u16))
}

pub enum Mouse {
    Drag(Drag),
    Copy,
    None
}

pub enum Pin {
    Hovered(String),
    Selected(String)
}

pub enum Map {
    Coord((u32, u32)),
    Zoom(u32)
}

pub enum HoverPinList {
    Up,
    Down
}

pub enum PinList {
    Hover(HoverPinList),
    Select
}

pub enum Change {
    Map(Map),
    Pin(Pin),
    PinList(PinList)
}

pub enum Action {
    Change(Change),
    Actions(Vec<Action>),
    Mouse(Mouse),
    ReRender,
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
            mode: 0
        }
    }

    pub fn init(&mut self) {
        terminal::enable_raw_mode().unwrap();
        self.stdout.queue(cursor::Hide).unwrap();
        self.stdout.queue(event::EnableMouseCapture).unwrap();
        self.flush();
    }

    pub fn on_event(&mut self, max_zoom: u32, map: &map::Map, spidey_pins: &pins::Pins) -> Action {
        if poll(Duration::from_millis(100)).unwrap() {
            if self.mode == 0 { // Main mode
                let move_by = ((max_zoom + 1) - map.zoom) as f32 / 5.0;
                match read().unwrap() {
                    Event::Key(event) => match event.code {
                        KeyCode::Up    | KeyCode::Char('k') => Action::Change(Map::Coord((map.lat + move_by, map.lon))),
                        KeyCode::Down  | KeyCode::Char('j') => Action::Change(Map::Coord((map.lat - move_by, map.lon))),
                        KeyCode::Left  | KeyCode::Char('h') => Action::Change(Map::Coord((map.lat, map.lon - move_by))),
                        KeyCode::Right | KeyCode::Char('l') => Action::Change(Map::Coord((map.lat, map.lon + move_by))),
                        KeyCode::Char('a') => Action::Change(Map::Zoom(map.zoom + 1)),
                        KeyCode::Char('z') => Action::Change(Map::Zoom(map.zoom - 1)),

                        KeyCode::Tab   => Action::Change(Pin::Hovered(spidey_pins.increament_hovered_pin_id())),
                        KeyCode::Enter => {
                            if spidey_pins.hovered_pin_id.is_some() { Action::Change(Pin::Selected(spidey_pins.increament_hovered_pin_id())) }
                            else { Action::None }
                        },

                        KeyCode::Char('q') => Action::Quit,
                        _ => Action::None
                    },
                    _ => Action::None
                }
            } else if self.mode == 1 { // Panel Mode
                match read().unwrap() {
                    Event::Key(event) => match event.code {
                        KeyCode::Up   | KeyCode::Char('k') => Action::Change(PinList::Hover(HoverPinList::Up)),
                        KeyCode::Down | KeyCode::Char('j') => Action::Change(PinList::Hover(HoverPinList::Down)),
                        KeyCode::Enter => Action::Change(PinList::Select),
                        KeyCode::Esc   => Action::Back, // TODO: we can give it value for diff back

                        KeyCode::Char('q') => Action::Quit,

                        KeyCode::Char('c') => {
                            let ctrl_shift = event::KeyModifiers::CONTROL | event::KeyModifiers::SHIFT;
                            if event.modifiers == ctrl_shift && let Dragged(coord) = mouse { // TODO: check if mouse.coord is some
                                Action::Mouse(Mouse::Copy)
                            }
                        },
                        _ => Action::None
                    },
                    Event::Mouse(event) => match event.kind {
                        event::MouseEventKind::Drag(event::MouseButton::Left) => { // TODO check if its inside our panel's box and we are in pinview then do
                            if let Dragging((start, _)) = mouse {
                                Action::Mouse(Mouse::Drag(Drag::Dragging((start, (event.column, event.row)))))
                            } else {
                                Action::Mouse(Mouse::Drag(Drag::Dragging(((event.column, event.row), (event.column, event.row)))))
                            }
                        },
                        event::MouseEventKind::Up(event::MouseButton::Left) => {
                            if let Dragged(_) = mouse { Action::Actions(vec!(Mouse(None), Action::ReRender)) }
                            else if let Dragging(coord) = mouse { Action::Mouse(Dragged(coord)) }
                        },
                        _ => Action::None
                    },
                    _ => Action::None
                }
            } else { Action::None }
        } else { Action::None }
    }

    pub fn copy_to_clipboard(&mut self, content: String) {
        self.stdout.queue(clipboard::CopyToClipboard::to_clipboard_from(content)).unwrap();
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
