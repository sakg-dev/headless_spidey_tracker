mod frontend;
mod backend;
mod buffer;
mod map;
mod pin;
mod config; use config::*;

fn render(map: &map::Map, frontend: &mut frontend::Frontend, spidey_pins: &Vec<pin::SpideyPin>) -> Result<(), Box<dyn std::error::Error>> {
    let center_tile_pos = map.ll_to_tile_pos(map.zoom, map.lat, map.lon);
    let visible_tile_positions = map.get_visible_tile_positions(center_tile_pos, frontend.width as f32, frontend.height as f32);
    let dl_dir = backend::download_visible_tile_files(&visible_tile_positions, map.zoom, TILE_SOURCE, DOWNLOAD_TIMEOUT, PARALLEL_DOWNLOAD_LIMIT);
    let mut braille_buffer = buffer::BrailleBuffer::new();

    let visible_tiles = map.read_visible_tile_files(dl_dir, visible_tile_positions);
    map.transform_visible_tiles_to_buffer(visible_tiles, center_tile_pos, &mut braille_buffer, TILE_EXTENT as f32, frontend.width, frontend.height, frontend.rows, frontend.columns);

    let width = frontend.width as f32;
    let height = frontend.height as f32;
    let pixel_to_col_ratio = frontend.columns as f32 / width;
    let pixel_to_row_ratio = frontend.rows as f32 / height;
    for pin in spidey_pins {
        let pin_tile_pos = map.ll_to_tile_pos(map.zoom, pin.lat, pin.lng);
        let relative_pos = (pin_tile_pos.0 - center_tile_pos.0, pin_tile_pos.1 - center_tile_pos.1);
        let relative_pos = (relative_pos.0*map.pixel_scale, relative_pos.1*map.pixel_scale);
        let space_between_pin_and_border = (width/2.0 + relative_pos.0, height/2.0 + relative_pos.1);
        // rmv this condition and get all the points in the corner kinda like can be used to
        // show that there is a point in that direction..
        if space_between_pin_and_border.0 > 0.0 && space_between_pin_and_border.1 > 0.0 && space_between_pin_and_border.0 < width && space_between_pin_and_border.1 < height {
            let pin_term_pos = (space_between_pin_and_border.0*pixel_to_col_ratio, space_between_pin_and_border.1*pixel_to_row_ratio);
            let pin_term_pos = (pin_term_pos.0 as u32, pin_term_pos.1 as u32);

            let color = match pin.data {
                pin::SpideyPinType::WatchParty(_)  => (255, 0, 0),
                pin::SpideyPinType::Trailer(_)     => (255, 255, 255),
                pin::SpideyPinType::Confirmed(_)   => (0, 128, 0),
                pin::SpideyPinType::Rumored(ref r) => match r {
                    RumoredPin => (0, 0, 255),
                    ConfirmedRumoredPin => (56, 93, 56),
                },
                pin::SpideyPinType::None           => (0, 0, 0)
            };

            braille_buffer.append_pin('●', pin_term_pos, color);
        }
    }

    frontend.clear();
    frontend.render_buffer(braille_buffer.buffer);
    frontend.flush();

    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut frontend = frontend::Frontend::new();
    frontend.init();
    let mut map = map::Map::new(INITIAL_ZOOM, INITIAL_LAT, INITIAL_LON, PIXEL_SCALE as f32);

    let json_str = backend::get_req(SPIDEY_PIN_SOURCE);
    let spidey_pins = pin::parse_json(json_str);

    render(&map, &mut frontend, &spidey_pins)?; // first render

    loop {
        let changes_type = frontend.on_event(MAX_ZOOM, &map);
        match changes_type {
            frontend::ChangesType::Change(changes) => {
                if let Some(coord) = changes.coord {
                    map.lat = coord.0;
                    map.lon = coord.1;
                }
                if let Some(zoom) = changes.zoom {
                    if zoom <= MAX_ZOOM {
                        map.zoom = zoom
                    }
                    // else max zoom reached
                }

                // NOTE: here we haven't explicitely did resize event as that would take much
                // resource everytime, instead when other events happen, it recalculates
                frontend.recalculate_window_size();
                render(&map, &mut frontend, &spidey_pins)?;
            },
            frontend::ChangesType::Quit => break,
            frontend::ChangesType::None => ()
        }
    }
    frontend.close();
    Ok(())
}
