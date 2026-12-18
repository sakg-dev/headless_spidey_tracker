
#[derive(Debug, Clone)]
pub struct TerminalVal {
    pub value: char,
    pub coord: (u32, u32),
    pub color: (u8, u8, u8),
    pub highlight: Option<(u8, u8, u8)>
}

pub struct Buffer {
    pub buffer: Vec<TerminalVal>
}

impl Buffer {
    // TODO: or should we use a hashmap, coord as key to get latest only?
    pub fn new() -> Self {
        Self {
            buffer: vec!()
        }
    }

    pub fn append(&mut self, value: char, coord: (u32, u32), color: (u8, u8, u8), highlight: Option<(u8, u8, u8)>) {
        let term_val = TerminalVal {
            value: value,
            coord: coord,
            color: color,
            highlight: highlight
        };
        self.buffer.push(term_val);
    }

    pub fn coord_val(&self, coord: (u32, u32)) -> Option<&TerminalVal> {
        self.buffer.iter().find(|term_val| term_val.coord==coord)
    }

    pub fn remove(&mut self, coord: (u32, u32)) {
        let idx = self.buffer.iter().position(|v|v.coord==coord).unwrap();
        self.buffer.remove(idx);
    }

    pub fn clear(&mut self) {
        self.buffer = vec!();
    }
}
