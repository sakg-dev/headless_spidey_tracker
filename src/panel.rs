use crate::{ buffer, pins };

fn draw_panel(bb: ((u32, u32), (u32, u32)), panel_buffer: &mut buffer::Buffer, b_clr: (u8, u8, u8)) {
    // TODO: pls check if math here is correct
    for x in bb.0.0 .. bb.1.0+1 {
        for y in bb.0.1 .. bb.1.1+1 {
            if x == bb.0.0 && y == bb.0.1 {
                panel_buffer.append('╔', (x, y), b_clr, false);
            } else if x == bb.1.0 && y == bb.0.0 {
                panel_buffer.append('╗', (x, y), b_clr, false);
            } else if x == bb.0.0 && y == bb.1.1 {
                panel_buffer.append('╚', (x, y), b_clr, false);
            } else if x == bb.1.0 && y == bb.1.1 {
                panel_buffer.append('╝', (x, y), b_clr, false);
            } else if x == bb.0.0 || x == bb.1.0 {
                panel_buffer.append('║', (x, y), b_clr, false);
            } else if y == bb.0.1 || y == bb.1.1 {
                panel_buffer.append('═', (x, y), b_clr, false);
            } else {
                panel_buffer.append(' ', (x, y), b_clr, false);
            }
        }
    }
}

pub enum Panel {
    ListOfPin(ListOfPin),
    PinView(PinView)
}

pub struct ListOfPin {
    pub hovered_pin: String,
    pub pins_data: Vec<pins::SpideyPin>,
    bb: ((u32, u32), (u32, u32)), // tl, br
}

impl ListOfPin {
    pub fn new(pins_data: Vec<pins::SpideyPin>, bb: ((u32, u32), (u32, u32))) -> Self {
        ListOfPin {
            hovered_pin: pins_data[0].id.clone(),
            pins_data: pins_data,
            bb: bb
        }
    }

    pub fn transform_list_to_buffer(&self, mut panel_buffer: &mut buffer::Buffer, rows: u16, columns: u16) {
        let (tl, br) = self.bb;
        let bb = (
            ((columns as f32 * (tl.0 as f32 / 100.0)) as u32, (rows as f32 * (tl.1 as f32 / 100.0)) as u32),
            ((columns as f32 * (br.0 as f32 / 100.0)) as u32, (rows as f32 * (br.1 as f32 / 100.0)) as u32)
        );

        draw_panel(bb, &mut panel_buffer, (80, 0, 85));

        let mut line = 1;
        for pin_data in self.pins_data.clone() {
            let clr = pins::get_clr_pin(&pin_data.data);
            let highlighted = self.hovered_pin == pin_data.id;

            panel_buffer.append('●', (bb.0.0 + 1, bb.0.1 + line), clr, highlighted);
            panel_buffer.append(' ', (bb.0.0 + 2, bb.0.1 + line), clr, highlighted);
            panel_buffer.append('-', (bb.0.0 + 3, bb.0.1 + line), clr, highlighted);
            panel_buffer.append(' ', (bb.0.0 + 4, bb.0.1 + line), clr, highlighted);
            let s = pin_data.title.as_bytes();

            for i in 0..pin_data.title.len() {
                panel_buffer.append(s[i] as char, (bb.0.0 + 5 + i as u32, bb.0.1 + line), clr, highlighted);
            }

            line += 1;
        }
    }
}

pub struct PinView {
    pub pin_data: pins::SpideyPin,
    bb: ((u32, u32), (u32, u32)), // tl, br
}

impl PinView {
    pub fn new(pin_data: pins::SpideyPin, bb: ((u32, u32), (u32, u32))) -> Self {
        PinView {
            pin_data: pin_data,
            bb: bb
        }
    }

    pub fn transform_list_to_buffer(&self, mut panel_buffer: &mut buffer::Buffer, rows: u16, columns: u16) {
        let (tl, br) = self.bb;
        let bb = (
            ((columns as f32 * (tl.0 as f32 / 100.0)) as u32, (rows as f32 * (tl.1 as f32 / 100.0)) as u32),
            ((columns as f32 * (br.0 as f32 / 100.0)) as u32, (rows as f32 * (br.1 as f32 / 100.0)) as u32)
        );

        draw_panel(bb, &mut panel_buffer, (40, 0, 185));

        // let mut line = 1;
        // for pin_data in self.pins_data.clone() {
        //     let clr = pins::get_clr_pin(&pin_data.data);
        //     let highlighted = self.hovered_pin == pin_data.id;

        //     panel_buffer.append('●', (bb.0.0 + 1, bb.0.1 + line), clr, highlighted);
        //     panel_buffer.append(' ', (bb.0.0 + 2, bb.0.1 + line), clr, highlighted);
        //     panel_buffer.append('-', (bb.0.0 + 3, bb.0.1 + line), clr, highlighted);
        //     panel_buffer.append(' ', (bb.0.0 + 4, bb.0.1 + line), clr, highlighted);
        //     let s = pin_data.title.as_bytes();

        //     for i in 0..pin_data.title.len() {
        //         panel_buffer.append(s[i] as char, (bb.0.0 + 5 + i as u32, bb.0.1 + line), clr, highlighted);
        //     }

        //     line += 1;
        // }
    }
}
