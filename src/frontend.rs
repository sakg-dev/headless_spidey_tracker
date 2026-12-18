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
use crate::{map, buffer, pins, panel};

pub struct Frontend {
    pub width: u16,
    pub height: u16,
    pub columns: u16,
    pub rows: u16,
    pub stdout: Stdout,
    pub mode: u32 // mode as in where focusing atm - map:0, panel:1
}

#[derive(Clone)]
#[allow(dead_code)]
pub enum Drag {
    Dragging((u16, u16), (u16, u16)),
    Dragged((u16, u16), (u16, u16))
}

#[derive(Clone)]
#[allow(dead_code)]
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
    Coord((f32, f32)),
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
    Mouse(Mouse),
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

    pub fn on_event(&mut self, max_zoom: u32, map: &map::Map, spidey_pins: &pins::Pins, mouse: &Mouse, panel: &Option<panel::Panel>) -> Action {
        if poll(Duration::from_millis(100)).unwrap() {
            if self.mode == 0 { // Main mode
                let move_by = ((max_zoom + 1) - map.zoom) as f32 / 5.0;
                match read().unwrap() {
                    Event::Key(event) => match event.code {
                        KeyCode::Up    | KeyCode::Char('k') => Action::Change(Change::Map(Map::Coord((map.lat + move_by, map.lon)))),
                        KeyCode::Down  | KeyCode::Char('j') => Action::Change(Change::Map(Map::Coord((map.lat - move_by, map.lon)))),
                        KeyCode::Left  | KeyCode::Char('h') => Action::Change(Change::Map(Map::Coord((map.lat, map.lon - move_by)))),
                        KeyCode::Right | KeyCode::Char('l') => Action::Change(Change::Map(Map::Coord((map.lat, map.lon + move_by)))),
                        KeyCode::Char('a') => Action::Change(Change::Map(Map::Zoom(map.zoom + 1))),
                        KeyCode::Char('z') => Action::Change(Change::Map(Map::Zoom(map.zoom - 1))),

                        KeyCode::Tab   => {
                            if let Some(increment_hovered_pin_id) = spidey_pins.increment_hovered_pin_id() {
                                Action::Change(Change::Pin(Pin::Hovered(increment_hovered_pin_id)))
                            } else { Action::None }
                        },
                        KeyCode::Enter => {
                            if spidey_pins.hovered_pin_id.is_some() { Action::Change(Change::Pin(Pin::Selected(spidey_pins.hovered_pin_id.clone().unwrap()))) }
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
                        KeyCode::Up   | KeyCode::Char('k') => Action::Change(Change::PinList(PinList::Hover(HoverPinList::Up))),
                        KeyCode::Down | KeyCode::Char('j') => Action::Change(Change::PinList(PinList::Hover(HoverPinList::Down))),
                        KeyCode::Enter => Action::Change(Change::PinList(PinList::Select)),
                        KeyCode::Esc   => Action::Back, // LATER_TODO: we can give it value for diff back

                        KeyCode::Char('q') => Action::Quit,

                        KeyCode::Char('c') => {
                            let ctrl_shift = event::KeyModifiers::CONTROL | event::KeyModifiers::SHIFT;
                            if event.modifiers == ctrl_shift && let Mouse::Drag(Drag::Dragged(..)) = mouse {
                                Action::Mouse(Mouse::Copy)
                            } else {
                                Action::None
                            }
                        },
                        _ => Action::None
                    },
                    Event::Mouse(event) => match event.kind {
                        event::MouseEventKind::Drag(event::MouseButton::Left) => {
                            if panel.is_some() && let panel::Panel::PinView(pv) = panel.as_ref().unwrap() {
                                if pv.is_coord_inside(event.column as u32, event.row as u32) {
                                    if let Mouse::Drag(drag_type) = mouse {
                                        if let Drag::Dragging(start, _) = drag_type {
                                            Action::Mouse(Mouse::Drag(Drag::Dragging(*start, (event.column, event.row))))
                                        } else { Action::None }
                                    } else if let &Mouse::None = mouse {
                                        Action::Mouse(Mouse::Drag(Drag::Dragging((event.column, event.row), (event.column, event.row))))
                                    } else { Action::None }
                                } else { Action::None }
                            } else { Action::None }
                        },
                        event::MouseEventKind::Up(event::MouseButton::Left) => {
                            if let Mouse::Drag(Drag::Dragged(..)) = mouse { Action::Mouse(Mouse::None) }
                            else if let Mouse::Drag(Drag::Dragging(start, end)) = mouse { Action::Mouse(Mouse::Drag(Drag::Dragged(*start, *end))) }
                            else { Action::None }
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

            if let Some(hc) = term_val.highlight {
                self.stdout.queue(style::PrintStyledContent(term_val.value.with(color).on(style::Color::Rgb{r: hc.0, g: hc.1, b: hc.2}))).unwrap();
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
