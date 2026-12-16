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

    let mut panel:Option<panel::Panel> = None;

    render(&map, &mut frontend, &mut spidey_pins, &mut map_buffer, &mut pin_buffer)?; // first render

    // TODO: while rerendering, if possible, don't do the unnaccasery calculations
    loop {
        let changes_type = frontend.on_event(MAX_ZOOM, &map, &spidey_pins);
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
                    if frontend.mode == 0 {
                        if let Some(hovered_pin) = pin_changes.hovered_pin {
                            spidey_pins.hovered_pin_id = Some(hovered_pin);
                            // TODO: recalculating and rerendering map too which is useless and
                            // expensive, rather categorize render then render only pin chunk
                            render(&map, &mut frontend, &mut spidey_pins, &mut map_buffer, &mut pin_buffer)?;
                        } else if let Some(selected_pin_id) = pin_changes.selected_pin {
                            // creating an if let bcz if there is selected pin id but not visible so it will be none
                            if let Some((_term_coord, normalized_pins_id)) = spidey_pins.normalized_visible_pins.iter().find(|(_, ids)| ids.contains(&selected_pin_id)) {
                                frontend.mode = 1;

                                let normalized_pins_data = normalized_pins_id.into_iter().map(|p_id| spidey_pins.all_pins.iter().find(|p|p.id==*p_id).unwrap().clone()).collect::<Vec<_>>();
                                panel = Some(panel::Panel::ListOfPin(panel::ListOfPin::new(normalized_pins_data, ((70, 0), (100, 100)))));
                                if let panel::Panel::ListOfPin(lop) = panel.as_mut().unwrap() {
                                    lop.transform_list_to_buffer(&mut panel_buffer, frontend.rows, frontend.columns);
                                }
                                frontend.render_buffer(&panel_buffer.buffer);
                                panel_buffer.clear();
                                frontend.flush();
                            }
                        }
                    } else if frontend.mode == 1 {
                        if let Some(direction) = pin_changes.hovered_pin {
                            if let panel::Panel::ListOfPin(lop) = panel.as_mut().unwrap() {
                                let prev_hov_pin_idx = lop.pins_data.iter().position(|p|p.id==lop.hovered_pin).unwrap();
                                let new_hov_pin_idx = if direction == String::from("up") {
                                    if prev_hov_pin_idx == 0 {
                                        lop.pins_data.len()-1
                                    } else {
                                        prev_hov_pin_idx-1
                                    }
                                } else {
                                    if prev_hov_pin_idx == lop.pins_data.len()-1 {
                                        0
                                    } else {
                                        prev_hov_pin_idx+1
                                    }
                                };
                                lop.hovered_pin = lop.pins_data[new_hov_pin_idx].id.to_string();
                                lop.transform_list_to_buffer(&mut panel_buffer, frontend.rows, frontend.columns);
                            }
                        } else if let Some(_) = pin_changes.selected_pin {
                            if let panel::Panel::ListOfPin(lop) = panel.as_ref().unwrap() {
                                let selected_pin_id = lop.hovered_pin.clone();
                                let pin_data = lop.pins_data.iter().find(|p|p.id==selected_pin_id).unwrap().clone();
                                panel = Some(panel::Panel::PinView(panel::PinView::new(pin_data, ((70, 0), (100, 100)), frontend.rows, frontend.columns)));
                            }
                            if let panel::Panel::PinView(pv) = panel.as_mut().unwrap() {
                                pv.transform_list_to_buffer(&mut panel_buffer, frontend.rows, frontend.columns);
                            }
                        }
                        frontend.render_buffer(&panel_buffer.buffer);
                        // panel_buffer.clear(); // TODO check is disabling it breaks somewhere
                        frontend.flush();
                    }
                }
            },
            frontend::ChangesType::Mouse(mouse_change) => {
                if let panel::Panel::PinView(pv) = panel.as_ref().unwrap() {
                    let end_coord = if mouse_change.end_coord.is_some() { mouse_change.end_coord } else { mouse_change.start_coord };
                    if mouse_change.copy {
                        // TODO: stuff which is not in buffer not included
                        let text = pv.find_highlighted_text(&mut panel_buffer, mouse_change.start_coord.unwrap(), end_coord.unwrap(), frontend.columns);
                        frontend.copy_to_clipboard(text);
                        frontend.mouse.copy = false;
                    }
                    // TODO: if tried to select stuff which is not in buffer, it does weird | can't
                    // select from bottom to top
                    panel_buffer.buffer = pv.highlight(&mut panel_buffer, mouse_change.start_coord.unwrap(), end_coord.unwrap(), frontend.columns);
                    frontend.render_buffer(&panel_buffer.buffer);
                    frontend.flush();
                }
            },
            frontend::ChangesType::ReRender => {
                // TODO: kindof bugs out when re select stuff
                if let panel::Panel::PinView(pv) = panel.as_ref().unwrap() {
                    panel_buffer.buffer = pv.rmv_highlight(&mut panel_buffer);
                    frontend.render_buffer(&panel_buffer.buffer);
                    frontend.flush();
                }
            },
            frontend::ChangesType::Back => {
                panel = None;
                frontend.mode = 0;
                render(&map, &mut frontend, &mut spidey_pins, &mut map_buffer, &mut pin_buffer)?;
                // TODO: here we do a match case and close panel if its list or if
                // its a pin_view so go back to list..
            },
            frontend::ChangesType::Quit => break,
            frontend::ChangesType::None => ()
        }
    }

    frontend.close();

    Ok(())
}
