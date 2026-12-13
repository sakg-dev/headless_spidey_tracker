use crate::{ buffer, pins };

pub struct ListOfPin {
    pub pins_data: Vec<pins::SpideyPin>,
    bb: ((u32, u32), (u32, u32), (u32, u32), (u32, u32)) // ((tl), (tr), (bl), (br))
}

impl ListOfPin {
    pub fn new(pins_data: Vec<pins::SpideyPin>, bb: ((u32, u32), (u32, u32), (u32, u32), (u32, u32))) -> Self {
        ListOfPin {
            pins_data: pins_data,
            bb: bb
        }
    }

    pub fn transform_list_to_buffer(&self, panel_buffer: &mut buffer::Buffer, rows: u16, columns: u16) {
        // let bb = if self.left_direction { // tl, tr, br, bl
        //     (
        //         (0, 0),
        //         (columns/self.size.0, 0),
        //         (columns/self.size.0, rows/self.size.1),
        //         (0, rows/self.size.1)
        //     )
        // } else {
        //     (
        //         (columns - columns/self.size.0, 0),
        //         (columns, 0),
        //         (columns, rows),
        //         (columns/self.size.0, rows/self.size.1)
        //     )
        // };
        let (tl, tr, bl, br) = self.bb;
        let bb = (
            (columns as u32 * (tl.0/100), rows as u32 * (tl.1/100)),
            (columns as u32 * (tr.0/100), rows as u32 * (tr.1/100)),
            (columns as u32 * (bl.0/100), rows as u32 * (bl.1/100)),
            (columns as u32 * (br.0/100), rows as u32 * (br.1/100)),
        );

        for i in 1..10 {
            panel_buffer.append('#', (i, bb.0.1), (255, 255, 0), false);
        }

        // panic!();
    }
}
