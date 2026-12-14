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
            let mut col = bb.0.0 + 2;
            append_string(String::from(" - "), &mut panel_buffer, &mut line, &mut col, bb, clr, highlighted, columns, false);
            append_string(pin_data.title, &mut panel_buffer, &mut line, &mut col, bb, clr, highlighted, columns, false);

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

        let mut line = 1;
        let clr = pins::get_clr_pin(&self.pin_data.data);

        match self.pin_data.data {
            pins::SpideyPinType::WatchParty(ref data) => {
                // pub image_src             : Option<String>,
                // pub card_thumb_img        : Option<String>,
                // pub content_creator_name  : Option<String>,
                // pub msg_center_ticker_msg : Option<String>,
                // pub watch_party_date_time : Option<String>,
                // pub watch_party_link      : Option<String>,
                // pub watch_party_save_date_label : Option<String>,
                // pub watch_party_save_date_icons : Option<String>,
                // pub watch_party_copy      : Option<String>,
                // pub watch_party_cta_text  : Option<String>,
                // pub url                   : Option<String>,
                // pub created_at            : Option<String>,
                // pub hidden                : Option<bool>

                // println!("\x1B]8;;https://example.org\x1B\\link text\x1B]8;;\x1B\\\n");
                if let Some(img_src) = &data.image_src {
                    // col = append_string(format!("image: {}", img_src), &mut panel_buffer, line, col, bb, clr, false, columns);
                    // println!("{}, {}", col+bb.0.0, columns);
                    // println!("{:?}", String::from("Hey this is what I have been looking for, test testtest testtesttest testtesttesttest testtesttesttesttest testtesttesttesttesttest").as_bytes().chunks((columns as u32-bb.0.0) as usize));
                    let s = format!("image: {}", img_src);
                    let mut col = bb.0.0 + 1;
                    let mut line = bb.0.1 + 1;
                    append_string(format!("image: {}", img_src), &mut panel_buffer, &mut line, &mut col, bb, clr, false, columns, true);
                    // panic!();
                }
            },
            pins::SpideyPinType::Trailer(ref data)    => (),
            pins::SpideyPinType::Confirmed(ref data)  => (),
            pins::SpideyPinType::Rumored(ref data)    => (),
            pins::SpideyPinType::None => (),
        }
    }
}

fn append_string(s: String, panel_buffer: &mut buffer::Buffer, line: &mut u32, col: &mut u32, bb:((u32, u32), (u32, u32)), clr: (u8, u8, u8), highlighted: bool, columns: u16, link_trait: bool) {
    if link_trait {
        // divide string into chunks(columns) and js render
        // let padding = col - bb.0.0;
        let chunks = s.as_bytes().chunks((columns as u32-bb.0.0-2) as usize).collect::<Vec<_>>();
        for chunk in chunks {
            for i in 0..chunk.len() {
                panel_buffer.append(chunk[i] as char, (*col + i as u32, *line), clr, highlighted);
            }
            *line += 1;
        }
    } else {
        let words = s.split(" ").map(|s|s.as_bytes()).collect::<Vec<_>>();

        for word in &words {
            if *col + word.len() as u32 > columns as u32 {
                // split
                *line += 1;
                *col = bb.0.0 + 1;
            } else {
                // append
                for i in 0..word.len() {
                    panel_buffer.append(word[i] as char, (*col + i as u32, *line), clr, highlighted);
                }
                *col += word.len() as u32;
                if words.iter().position(|w|*w==*word).unwrap() != words.len() - 1 {
                    panel_buffer.append(' ', (*col as u32, *line), clr, highlighted);
                    *col += 1;
                }
            }
        }
    }
}
