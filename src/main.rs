mod frontend;
mod backend;
mod buffer;
mod braille;
mod map;
mod pins;
mod panel;
mod config; use config::*;

fn render(map: &map::Map, frontend: &mut frontend::Frontend, spidey_pins: &mut pins::Pins, mut map_buffer: &mut buffer::Buffer, mut pin_buffer: &mut buffer::Buffer) -> Result<(), Box<dyn std::error::Error>> {
    let center_tile_pos = map.ll_to_tile_pos(map.zoom, map.lat, map.lon);
    let visible_tile_positions = map.get_visible_tile_positions(center_tile_pos, frontend.width as f32, frontend.height as f32);
    let dl_dir = backend::download_visible_tile_files(&visible_tile_positions, map.zoom, TILE_SOURCE, DOWNLOAD_TIMEOUT, PARALLEL_DOWNLOAD_LIMIT);

    let visible_tiles = map.read_visible_tile_files(dl_dir, visible_tile_positions);

    map.transform_visible_tiles_to_buffer(visible_tiles, center_tile_pos, &mut map_buffer, TILE_EXTENT as f32, frontend.width, frontend.height, frontend.rows, frontend.columns);

    spidey_pins.transform_visible_pins_to_buffer(frontend.width as f32, frontend.height as f32, frontend.columns as f32, frontend.rows as f32, map.zoom, center_tile_pos, map.pixel_scale, &mut pin_buffer);

    frontend.clear();

    frontend.render_buffer(&map_buffer.buffer);
    frontend.render_buffer(&pin_buffer.buffer);

    map_buffer.clear();
    pin_buffer.clear();

    frontend.flush();

    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut frontend = frontend::Frontend::new();
    frontend.init();

    let mut map = map::Map::new(INITIAL_ZOOM, INITIAL_LAT, INITIAL_LON, PIXEL_SCALE as f32);

    let json_str = backend::get_req(SPIDEY_PIN_SOURCE);
    let mut spidey_pins = pins::Pins::new(json_str);

    let mut map_buffer = buffer::Buffer::new();
    let mut pin_buffer = buffer::Buffer::new();
    let mut panel_buffer = buffer::Buffer::new();

    render(&map, &mut frontend, &mut spidey_pins, &mut map_buffer, &mut pin_buffer)?; // first render

    // TODO: while rerendering, if possible, don't do the unnaccasery calculations
    loop {
        let changes_type = frontend.on_event(MAX_ZOOM, &map, &mut spidey_pins);
        match changes_type {
            frontend::ChangesType::Change(changes) => match changes {
                frontend::Changes::Map(map_changes) => {
                    if let Some(coord) = map_changes.coord {
                        map.lat = coord.0;
                        map.lon = coord.1;
                    } else if let Some(zoom) = map_changes.zoom {
                        if zoom <= MAX_ZOOM { map.zoom = zoom } // else max zoom reached
                    }
                    // NOTE: here we haven't explicitely did resize event as that would take much
                    // resource everytime, instead when other events happen, it recalculates
                    frontend.recalculate_window_size();
                    render(&map, &mut frontend, &mut spidey_pins, &mut map_buffer, &mut pin_buffer)?;
                },
                frontend::Changes::Pin(pin_changes) => {
                    if let Some(hovered_pin) = pin_changes.hovered_pin {
                        spidey_pins.hovered_pin_id = Some(hovered_pin);
                        render(&map, &mut frontend, &mut spidey_pins, &mut map_buffer, &mut pin_buffer)?;
                    } else if let Some(selected_pin_id) = pin_changes.selected_pin {
                        // let pins::SpideyPin { lng, lat, ..} = spidey_pins.all_pins.iter().find(|p|p.id==selected_pin_id).unwrap();
                        let (term_coord, normalized_pins_id) = spidey_pins.normalized_visible_pins.iter().find(|(_, ids)| ids.contains(&selected_pin_id)).unwrap();
                        // TODO: here check if it contains single pin, if yes js show bruh or else give list
                        // let a:pins::SpideyPin = spidey_pins.all_pins.iter().find(|p| p.id==selected_pin_id).unwrap().clone();
                        let normalized_pins_data = normalized_pins_id.into_iter().map(|p_id| spidey_pins.all_pins.iter().find(|p|p.id==*p_id).unwrap().clone()).collect::<Vec<_>>();
                        let panel = panel::ListOfPin::new(normalized_pins_data, ((0, 0), (10, 0), (0, 20), (10, 20)));
                        panel.transform_list_to_buffer(&mut panel_buffer, frontend.rows, frontend.columns);
                        frontend.render_buffer(&panel_buffer.buffer);
                        frontend.flush();
                    }
                    // TODO: not optimizing here as its not causing much issue atm..
                }
            },
            frontend::ChangesType::Quit => break,
            frontend::ChangesType::None => ()
        }
    }

    frontend.close();

    Ok(())
}
