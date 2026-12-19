use crate::{ buffer, pins, backend };
use image::{ ImageReader, DynamicImage };

fn draw_panel(bb: ((u32, u32), (u32, u32)), panel_buffer: &mut buffer::Buffer, b_clr: (u8, u8, u8)) {
    // TODO: pls check if math here is correct
    for x in bb.0.0 .. bb.1.0+1 {
        for y in bb.0.1 .. bb.1.1+1 {
            if x == bb.0.0 && y == bb.0.1 {
                panel_buffer.append('╔', (x, y), b_clr, None);
            } else if x == bb.1.0 && y == bb.0.1 {
                panel_buffer.append('╗', (x, y), b_clr, None);
            } else if x == bb.0.0 && y == bb.1.1 {
                panel_buffer.append('╚', (x, y), b_clr, None);
            } else if x == bb.1.0 && y == bb.1.1 {
                panel_buffer.append('╝', (x, y), b_clr, None);
            } else if x == bb.0.0 || x == bb.1.0 {
                panel_buffer.append('║', (x, y), b_clr, None);
            } else if y == bb.0.1 || y == bb.1.1 {
                panel_buffer.append('═', (x, y), b_clr, None);
            } else {
                panel_buffer.append(' ', (x, y), b_clr, None);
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
    bb: ((u32, u32), (u32, u32)), // tl, br - (col, row)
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
            let highlight = if highlighted { Some((255, 255, 0)) } else { None };

            panel_buffer.append('●', (bb.0.0 + 1, bb.0.1 + line), clr, highlight);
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
    pub fn new(pin_data: pins::SpideyPin, bb: ((u32, u32), (u32, u32)), rows: u16, columns: u16) -> Self {
        let (tl, br) = bb;
        // converting percentage to cols and rows
        let bb = (
            ((columns as f32 * (tl.0 as f32 / 100.0)) as u32, (rows as f32 * (tl.1 as f32 / 100.0)) as u32),
            ((columns as f32 * (br.0 as f32 / 100.0)) as u32, (rows as f32 * (br.1 as f32 / 100.0)) as u32)
        );

        PinView {
            pin_data: pin_data,
            bb: bb
        }
    }

    pub fn transform_list_to_buffer(&self, mut panel_buffer: &mut buffer::Buffer, columns: u16) {
        let bb = self.bb;

        draw_panel(bb, &mut panel_buffer, (40, 0, 185));

        let clr = pins::get_clr_pin(&self.pin_data.data);
        let mut col = bb.0.0 + 1;
        let mut line = bb.0.1 + 1;

        match self.pin_data.data {
            pins::SpideyPinType::WatchParty(ref data) => {
                if let Some(img_src) = &data.image_src {
                    let img_path = backend::download_media_file(img_src);
                    let img = ImageReader::open(img_path).unwrap().decode().unwrap();

                    {
                        // let img = ImageReader::open(img_path).unwrap();
                        // println!("{:?}",img.into_dimensions()); // (900, 647) | 900*647 = 582300
                        // println!("{:?}",img.decode().unwrap().into_rgb8().len()); // 1746900 | 900*647*3 = 1746900
                        // println!("{:?}",img.decode().unwrap().into_rgb8().pixels().len()); // 582300 (have Pixel<(u8, u8, u8)>)
                        // println!("{:?}",img.decode().unwrap().into_rgb8().rows().len()); // 647
                        // let a = img.decode().unwrap().into_rgb8(); println!("{:?}", a.len()/a.rows().len()); // 2700
                        // panic!();
                    }

                    // no_of_pixel_in_row/cols = per col pixel
                    // no_of_pixel_in_col/rows = per row pixel
                    let rgb_img = img.into_rgb8();
                    let dimensions = rgb_img.dimensions();
                    let rgb_img_pixels = rgb_img.pixels();

                    let col_len = rgb_img.rows().len() as u32; // per col length
                    let row_len = rgb_img_pixels.len() as u32 / col_len; // per row length

                    // TODO: img might be stretched, but later we want either it like full width and relative height?
                    let per_row_pixels = col_len / (bb.1.1 - bb.0.1 - 2); // height
                    let per_col_pixels = row_len / (bb.1.0 - bb.0.0 - 2); // width

                    // let mut img_buffer = vec!();
                    for row in bb.0.1+1..bb.1.1-1 {
                        for col in bb.0.0+1..bb.1.0-1 {
                            let relative_col = col - bb.0.0 - 1;
                            let relative_row = row - bb.0.1 - 1;

                            let mut bg:Option<(u8, u8, u8)> = None;

                            let start_pixel = relative_row*row_len + per_row_pixels*relative_col;

                            for y in start_pixel..start_pixel+per_row_pixels-1 {
                                for x in start_pixel..start_pixel+per_col_pixels-1 {
                                    let r = rgb_img.get(((y*row_len)+x) as usize);
                                    if let None = r { dbg!((y*row_len)+x, x, y); panic!() }
                                    // let r = rgb_img.get((y*row_len+x) as usize).unwrap();
                                    // let g = rgb_img.get(((y*row_len+x)+1) as usize).unwrap();
                                    // let b = rgb_img.get(((y*row_len+x)+2) as usize).unwrap();
                                    // bg = Some(find_rgb_average(bg, (*r, *g, *b)));
                                }
                            }
                            panel_buffer.append(' ', (row, col), (0, 0, 0), bg);
                        }
                    }

                    // panic!();

                    // append_string(format!("image: {}", img_src), &mut panel_buffer, &mut line, &mut col, bb, clr, false, columns, true) 
                }
                if let Some(card_thumb_img) = &data.card_thumb_img { line+=1; append_string(format!("card thumb image: {}", card_thumb_img), &mut panel_buffer, &mut line, &mut col, bb, clr, false, columns, true) }
                if let Some(content_creator_name) = &data.content_creator_name { line+=1; append_string(format!("By: {}", content_creator_name), &mut panel_buffer, &mut line, &mut col, bb, clr, false, columns, true) }
                if let Some(msg_center_ticker_msg) = &data.msg_center_ticker_msg { line+=1; append_string(format!("Message from Center Ticker: {}", msg_center_ticker_msg), &mut panel_buffer, &mut line, &mut col, bb, clr, false, columns, true) }
                if let Some(watch_party_date_time) = &data.watch_party_date_time { line+=1; append_string(format!("WatchParty Date: {}", watch_party_date_time), &mut panel_buffer, &mut line, &mut col, bb, clr, false, columns, true) }
                if let Some(watch_party_link) = &data.watch_party_link { line+=1; append_string(format!("WatchParty Link: {}", watch_party_link), &mut panel_buffer, &mut line, &mut col, bb, clr, false, columns, true) }
                if let Some(url) = &data.url { line+=1; append_string(format!("Link: {}", url), &mut panel_buffer, &mut line, &mut col, bb, clr, false, columns, true) }
            },
            pins::SpideyPinType::Trailer(ref data)    => {
                if let Some(img_src) = &data.image_src { append_string(format!("image: {}", img_src), &mut panel_buffer, &mut line, &mut col, bb, clr, false, columns, true) }
                if let Some(card_thumb_img) = &data.card_thumb_img { line+=1; append_string(format!("card thumb image: {}", card_thumb_img), &mut panel_buffer, &mut line, &mut col, bb, clr, false, columns, true) }
                if let Some(trailer_src) = &data.trailer_src { line+=1; append_string(format!("Trailer Link: {}", trailer_src), &mut panel_buffer, &mut line, &mut col, bb, clr, false, columns, true) }
                if let Some(url) = &data.url { line+=1; append_string(format!("Link: {}", url), &mut panel_buffer, &mut line, &mut col, bb, clr, false, columns, true) }
            },
            pins::SpideyPinType::Confirmed(ref data)  => {
                if let Some(img_src) = &data.image_src { append_string(format!("image: {}", img_src), &mut panel_buffer, &mut line, &mut col, bb, clr, false, columns, true) }
                if let Some(card_thumb_img) = &data.card_thumb_img { line+=1; append_string(format!("card thumb image: {}", card_thumb_img), &mut panel_buffer, &mut line, &mut col, bb, clr, false, columns, true) }
                if let Some(pano_ticker_msg) = &data.pano_ticker_msg { line+=1; append_string(format!("ticker msg: {}", pano_ticker_msg), &mut panel_buffer, &mut line, &mut col, bb, clr, false, columns, true) }
                if let Some(google_maps_embed_pano_url) = &data.google_maps_embed_pano_url { line+=1; append_string(format!("Map Pano Link: {}", google_maps_embed_pano_url.join(", ")), &mut panel_buffer, &mut line, &mut col, bb, clr, false, columns, true) }
                if let Some(lightbox_media_source) = &data.lightbox_media_source { line+=1; append_string(format!("Lightbox Source: {}", lightbox_media_source), &mut panel_buffer, &mut line, &mut col, bb, clr, false, columns, true) }
                if let Some(url) = &data.url { line+=1; append_string(format!("Link: {}", url), &mut panel_buffer, &mut line, &mut col, bb, clr, false, columns, true) }
            },
            pins::SpideyPinType::Rumored(ref pin)    => match pin {
                pins::RumoredPinType::RumoredPin(data)          => {
                    if let Some(img_src) = &data.image_src { append_string(format!("image: {}", img_src), &mut panel_buffer, &mut line, &mut col, bb, clr, false, columns, true) }
                    if let Some(card_thumb_img) = &data.card_thumb_img { line+=1; append_string(format!("card thumb image: {}", card_thumb_img), &mut panel_buffer, &mut line, &mut col, bb, clr, false, columns, true) }
                    if let Some(lightbox_video_src) = &data.lightbox_video_src { line+=1; append_string(format!("lightbox video: {}", lightbox_video_src), &mut panel_buffer, &mut line, &mut col, bb, clr, false, columns, true) }
                    if let Some(lightbox_images) = &data.lightbox_images { line+=1; append_string(format!("Lighbox images: {}", lightbox_images.join(", ")), &mut panel_buffer, &mut line, &mut col, bb, clr, false, columns, true) }
                    if let Some(location) = &data.location { line+=1; append_string(format!("Location: {}", location), &mut panel_buffer, &mut line, &mut col, bb, clr, false, columns, true) }
                    if let Some(display_location) = &data.display_location { line+=1; append_string(format!("Display location: {}", display_location), &mut panel_buffer, &mut line, &mut col, bb, clr, false, columns, true) }
                    if let Some(url) = &data.url { line+=1; append_string(format!("Link: {}", url), &mut panel_buffer, &mut line, &mut col, bb, clr, false, columns, true) }
                    if let Some(fan_x_handle) = &data.fan_x_handle { line+=1; append_string(format!("Fan X Handle: {}", fan_x_handle), &mut panel_buffer, &mut line, &mut col, bb, clr, false, columns, true) }
                    if let Some(x_msg) = &data.x_msg { line+=1; append_string(format!("X Message: {}", x_msg), &mut panel_buffer, &mut line, &mut col, bb, clr, false, columns, true) }
                },
                pins::RumoredPinType::ConfirmedRumoredPin(data) => {
                    if let Some(img_src) = &data.image_src { append_string(format!("image: {}", img_src), &mut panel_buffer, &mut line, &mut col, bb, clr, false, columns, true) }
                    if let Some(card_thumb_img) = &data.card_thumb_img { line+=1; append_string(format!("card thumb image: {}", card_thumb_img), &mut panel_buffer, &mut line, &mut col, bb, clr, false, columns, true) }
                    if let Some(lightbox_video_src) = &data.lightbox_video_src { line+=1; append_string(format!("lightbox video: {}", lightbox_video_src), &mut panel_buffer, &mut line, &mut col, bb, clr, false, columns, true) }
                    if let Some(lightbox_images) = &data.lightbox_images { line+=1; append_string(format!("Lighbox images: {}", lightbox_images.join(", ")), &mut panel_buffer, &mut line, &mut col, bb, clr, false, columns, true) }
                    if let Some(location) = &data.location { line+=1; append_string(format!("Location: {}", location), &mut panel_buffer, &mut line, &mut col, bb, clr, false, columns, true) }
                    if let Some(display_location) = &data.display_location { line+=1; append_string(format!("Display location: {}", display_location), &mut panel_buffer, &mut line, &mut col, bb, clr, false, columns, true) }
                    if let Some(url) = &data.url { line+=1; append_string(format!("Link: {}", url), &mut panel_buffer, &mut line, &mut col, bb, clr, false, columns, true) }
                    if let Some(fan_x_handle) = &data.fan_x_handle { line+=1; append_string(format!("Fan X Handle: {}", fan_x_handle), &mut panel_buffer, &mut line, &mut col, bb, clr, false, columns, true) }
                    if let Some(x_msg) = &data.x_msg { line+=1; append_string(format!("X Message: {}", x_msg), &mut panel_buffer, &mut line, &mut col, bb, clr, false, columns, true) }
                }
            },
            pins::SpideyPinType::None => (),
        }
    }

    pub fn highlight(&self, panel_buffer: &mut buffer::Buffer, start_coord: (u16, u16), end_coord: (u16, u16), columns: u16) -> Vec<buffer::TerminalVal> {
        // 2d to 1d then check if its in-between
        let c = columns - self.bb.0.0 as u16;
        let start = two_to_one_d(start_coord, c) - 1;
        let end   = two_to_one_d(end_coord, c);
        let new_buffer = panel_buffer.buffer.iter_mut().map(|b|{
            if b.coord.1 != self.bb.0.1 && b.coord.0 != self.bb.0.0 && b.coord.1 != self.bb.1.1 && b.coord.0 != self.bb.1.0  {
                let v = two_to_one_d((b.coord.0 as u16, b.coord.1 as u16), c);
                if v >= start && v <= end {
                    b.highlight = Some((255, 255, 0));
                } else {
                    b.highlight = None;
                }
            }
            b.clone()
        }).collect::<Vec<_>>();
        new_buffer
    }

    pub fn rmv_highlight(&self, panel_buffer: &mut buffer::Buffer) -> Vec<buffer::TerminalVal> {
        // 2d to 1d then check if its in-between
        let new_buffer = panel_buffer.buffer.iter_mut().map(|b|{
            b.highlight = None;
            b.clone()
        }).collect::<Vec<_>>();
        new_buffer
    }

    pub fn find_highlighted_text(&self, panel_buffer: &buffer::Buffer, start_coord: (u16, u16), end_coord: (u16, u16), columns: u16) -> String {
        // similar like highlight
        let c = columns - self.bb.0.0 as u16;
        let start = two_to_one_d(start_coord, c) - 1;
        let end   = two_to_one_d(end_coord, c);
        let mut text = String::new();

        for b in &panel_buffer.buffer {
            if b.coord.1 != self.bb.0.1 && b.coord.0 != self.bb.0.0 && b.coord.1 != self.bb.1.1 && b.coord.0 != self.bb.1.0  {
                let v = two_to_one_d((b.coord.0 as u16, b.coord.1 as u16), c);
                if v >= start && v <= end {
                    text.push(b.value);
                }
            }
        }
        text
    }

    pub fn is_coord_inside(&self, col: u32, row: u32) -> bool {
        col > self.bb.0.0 && col < self.bb.1.0 && row > self.bb.0.1 && row < self.bb.1.1
    }
}

fn find_rgb_average(first_rgb: Option<(u8, u8, u8)>, second_rgb: (u8, u8, u8)) -> (u8, u8, u8) {
    if let Some(first_rgb) = first_rgb {
        let r = ((first_rgb.0 as u32 + second_rgb.0 as u32) / 2) as u8;
        let g = ((first_rgb.1 as u32 + second_rgb.1 as u32) / 2) as u8;
        let b = ((first_rgb.2 as u32 + second_rgb.2 as u32) / 2) as u8;
        // if first_rgb.2 < 0 || second_rgb.2 <0 { dbg!(first_rgb, second_rgb); panic!(); }
        (r, g, b)
    } else {
        second_rgb
    }
}

fn two_to_one_d(coord: (u16, u16), c: u16) -> u16 {
    ((coord.1 - 1) * c) + coord.0
}

fn append_string(s: String, panel_buffer: &mut buffer::Buffer, line: &mut u32, col: &mut u32, bb:((u32, u32), (u32, u32)), clr: (u8, u8, u8), highlighted: bool, columns: u16, splittable: bool) {
    let highlight = if highlighted { Some((255, 255, 0)) } else { None };
    if splittable {
        let chunks = s.as_bytes().chunks((columns as u32-bb.0.0 - 2) as usize).collect::<Vec<_>>();
        for chunk in chunks {
            for i in 0..chunk.len() {
                panel_buffer.append(chunk[i] as char, (*col + i as u32, *line), clr, highlight);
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
                    panel_buffer.append(word[i] as char, (*col + i as u32, *line), clr, highlight);
                }
                *col += word.len() as u32;
                if words.iter().position(|w|*w==*word).unwrap() != words.len() - 1 {
                    panel_buffer.append(' ', (*col as u32, *line), clr, highlight);
                    *col += 1;
                }
            }
        }
    }
}
