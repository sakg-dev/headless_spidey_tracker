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

    let mut panel:Option<panel::Panel> = None;
    let mut mouse = frontend::Mouse::None;

    // TODO: while rerendering, if possible, don't do the unnaccasery calculations
    loop {
        let action = frontend.on_event(MAX_ZOOM, &map, &spidey_pins, &mouse, &panel);
        match action {
            frontend::Action::Change(change) => match change {
                frontend::Change::Map(map_change) => {
                    match map_change {
                        frontend::Map::Coord(coord) => { map.lat = coord.0; map.lon = coord.1 },
                        frontend::Map::Zoom(zoom) => { if zoom <= MAX_ZOOM { map.zoom = zoom } }
                    }
                    frontend.recalculate_window_size();
                    render(&map, &mut frontend, &mut spidey_pins, &mut map_buffer, &mut pin_buffer)?;
                },
                frontend::Change::Pin(pin_change) => match pin_change {
                    frontend::Pin::Hovered(hovered_pin)      => {
                        spidey_pins.hovered_pin_id = Some(hovered_pin);
                        render(&map, &mut frontend, &mut spidey_pins, &mut map_buffer, &mut pin_buffer)?; // unnacasary calc
                    },
                    frontend::Pin::Selected(selected_pin_id) => {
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
                },
                frontend::Change::PinList(pin_list_change) => {
                    match pin_list_change {
                        frontend::PinList::Hover(hover_direction) => {
                            if let panel::Panel::ListOfPin(lop) = panel.as_mut().unwrap() {
                                let prev_hov_pin_idx = lop.pins_data.iter().position(|p|p.id==lop.hovered_pin).unwrap();
                                let new_hov_pin_idx = match hover_direction {
                                    frontend::HoverPinList::Up => { if prev_hov_pin_idx == 0 { lop.pins_data.len() - 1 } else { prev_hov_pin_idx - 1 } },
                                    frontend::HoverPinList::Down => { if prev_hov_pin_idx == lop.pins_data.len() - 1 { 0 } else { prev_hov_pin_idx + 1 } }
                                };
                                lop.hovered_pin = lop.pins_data[new_hov_pin_idx].id.to_string();
                                lop.transform_list_to_buffer(&mut panel_buffer, frontend.rows, frontend.columns);
                            }
                        },
                        frontend::PinList::Select => {
                            if let panel::Panel::ListOfPin(lop) = panel.as_ref().unwrap() {
                                let selected_pin_id = lop.hovered_pin.clone();
                                let pin_data = lop.pins_data.iter().find(|p|p.id==selected_pin_id).unwrap().clone();
                                panel = Some(panel::Panel::PinView(panel::PinView::new(pin_data, ((70, 0), (100, 100)), frontend.rows, frontend.columns)));
                            }
                            if let panel::Panel::PinView(pv) = panel.as_mut().unwrap() {
                                pv.transform_list_to_buffer(&mut panel_buffer, frontend.rows, frontend.columns);
                            }
                        }
                    }
                    frontend.render_buffer(&panel_buffer.buffer);
                    // panel_buffer.clear(); // Later_TODO check is disabling it breaks somewhere
                    frontend.flush();
                }
            },
            frontend::Action::Mouse(mouse_action) => {
                if let panel::Panel::PinView(pv) = panel.as_ref().unwrap() {
                    match mouse_action {
                        frontend::Mouse::Drag(ref drag_type) => {
                            match drag_type {
                                frontend::Drag::Dragging(start, end) => panel_buffer.buffer = pv.highlight(&mut panel_buffer, *start, *end, frontend.columns),
                                frontend::Drag::Dragged(start, end)  => panel_buffer.buffer = pv.highlight(&mut panel_buffer, *start, *end, frontend.columns)
                            }
                            mouse = mouse_action.clone()
                        },
                        frontend::Mouse::Copy => {
                            if let frontend::Mouse::Drag(frontend::Drag::Dragged(start, end)) = mouse {
                                let text = pv.find_highlighted_text(&mut panel_buffer, start, end, frontend.columns);
                                frontend.copy_to_clipboard(text);
                            }
                        },
                        frontend::Mouse::None => {
                            panel_buffer.buffer = pv.rmv_highlight(&mut panel_buffer);
                            mouse = mouse_action.clone();
                        }
                    }
                    frontend.render_buffer(&panel_buffer.buffer);
                    frontend.flush();
                }
            },
            frontend::Action::Back => {
                panel = None;
                frontend.mode = 0;
                render(&map, &mut frontend, &mut spidey_pins, &mut map_buffer, &mut pin_buffer)?;
            },
            frontend::Action::Quit => break,
            frontend::Action::None => ()
        }
    }

    frontend.close();

    Ok(())
}
