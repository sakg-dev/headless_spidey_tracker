use json;
use crate::buffer;
use std::f32::consts::PI;
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct WatchPartyPin {
    pub image_src             : Option<String>,
    pub card_thumb_img        : Option<String>,
    pub content_creator_name  : Option<String>,
    pub msg_center_ticker_msg : Option<String>,
    pub watch_party_date_time : Option<String>,
    pub watch_party_link      : Option<String>,
    pub watch_party_save_date_label : Option<String>,
    pub watch_party_save_date_icons : Option<String>,
    pub watch_party_copy      : Option<String>,
    pub watch_party_cta_text  : Option<String>,
    pub title                 : Option<String>,
    pub url                   : Option<String>,
    pub created_at            : Option<String>,
    pub hidden                : Option<bool>
}

#[derive(Debug, Clone)]
pub struct TrailerPin {
    pub image_src             : Option<String>,
    pub card_thumb_img        : Option<String>,
    pub title                 : Option<String>,
    pub trailer_src           : Option<String>,
    pub url                   : Option<String>,
    pub created_at            : Option<String>
}

#[derive(Debug, Clone)]
pub struct ConfirmedPin {
    pub image_src              : Option<String>,
    pub card_thumb_img         : Option<String>,
    pub title                  : Option<String>,
    pub pano_ticker_msg        : Option<String>, 
    pub google_maps_embed_pano_url : Option<Vec<String>>, // in og data, we had str and arr, here we make arr only(normalize kinda)
    pub lightbox_media_source : Option<String>,
    pub url                    : Option<String>,
    pub created_at             : Option<String>,
    pub hidden                 : Option<bool>
}

#[derive(Debug, Clone)]
pub struct RumoredPin {
    pub card_thumb_img        : Option<String>,
    pub image_src             : Option<String>,
    pub lightbox_video_src   : Option<String>,
    pub lightbox_images      : Option<Vec<String>>,
    pub location              : Option<String>,
    pub display_location      : Option<String>,
    pub title                 : Option<String>,
    pub url                   : Option<String>,
    pub created_at            : Option<String>,
    pub fan_x_handle          : Option<String>,
    pub x_msg                 : Option<String>,
    pub hidden                : Option<bool>
}

#[derive(Debug, Clone)]
pub struct ConfirmedRumoredPin {
    pub card_thumb_img        : Option<String>,
    pub image_src             : Option<String>,
    pub lightbox_video_src    : Option<String>, // NOTE: this, next and last is not found in the data still kept as it might be
    pub lightbox_images       : Option<Vec<String>>,
    pub location              : Option<String>,
    pub display_location      : Option<String>,
    pub title                 : Option<String>,
    pub url                   : Option<String>,
    pub created_at            : Option<String>,
    pub fan_x_handle          : Option<String>,
    pub x_msg                 : Option<String>,
    pub hidden                : Option<bool>
}

// Later_TODO: or make a single struct and say is_confirmed and other stuff?
#[derive(Debug, Clone)]
pub enum RumoredPinType {
    RumoredPin(RumoredPin),
    ConfirmedRumoredPin(ConfirmedRumoredPin)
}

#[derive(Debug, Clone)]
pub enum SpideyPinType {
    WatchParty(WatchPartyPin),
    Trailer(TrailerPin),
    Confirmed(ConfirmedPin),
    Rumored(RumoredPinType),
    None
}

// TODO: names are misleading, fix pls
#[derive(Debug, Clone)]
pub struct SpideyPin {
    pub id: String,
    pub lat: f32,
    pub lng: f32,
    pub data: SpideyPinType
}

fn to_string(v: &json::JsonValue) -> Option<String> {
    let s = v.as_str();
    if let Some(s) = s {
        return Some(s.to_string());
    }
    None
}

pub struct Pins {
    pub hovered_pin_id: Option<String>,
    pub all_pins: Vec<SpideyPin>,
    pub visible_pins_id: Vec<String>,
    pub normalized_visible_pins: HashMap<(u32, u32), Vec<String>>
}

impl Pins {
    pub fn new(json_str: String) -> Self {
        let data_json = json::parse(&json_str).unwrap();
    
        let mut all_pins: Vec<SpideyPin> = vec!();
        for pin in data_json["spideyPins"].members() {
            let pin_type = pin["pinType"].as_str().unwrap();
            let pin_data = match pin_type {
                "watchParty" => SpideyPinType::WatchParty( WatchPartyPin {
                    image_src             : to_string(&pin["imageSrc"]),
                    card_thumb_img        : to_string(&pin["cardThumbImg"]),
                    content_creator_name  : to_string(&pin["contentCreatorName"]),
                    msg_center_ticker_msg : to_string(&pin["msgCenterTickerMsg"]),
                    watch_party_date_time : to_string(&pin["watchPartyDateTime"]),
                    watch_party_link      : to_string(&pin["watchPartyLink"]),
                    watch_party_save_date_label : to_string(&pin["watchPartySaveDateLabel"]),
                    watch_party_save_date_icons : to_string(&pin["watchPartySaveDateIcons"]),
                    watch_party_copy      : to_string(&pin["watchPartyCopy"]),
                    watch_party_cta_text  : to_string(&pin["watchPartyCtaText"]),
                    title                 : to_string(&pin["title"]),
                    url                   : to_string(&pin["url"]),
                    created_at            : to_string(&pin["createdAt"]),
                    hidden                : if let Some(b_v) = pin["hidden"].as_bool() { Some(b_v) } else {None}
                }),
                "trailer" => SpideyPinType::Trailer( TrailerPin {
                    image_src             : to_string(&pin["imageSrc"]),
                    card_thumb_img        : to_string(&pin["cardThumbImg"]),
                    title                 : to_string(&pin["title"]),
                    trailer_src           : to_string(&pin["trailerSrc"]),
                    url                   : to_string(&pin["url"]),
                    created_at            : to_string(&pin["createdAt"])
                }),
                "confirmed" => SpideyPinType::Confirmed( ConfirmedPin {
                    image_src              : to_string(&pin["imageSrc"]),
                    card_thumb_img         : to_string(&pin["cardThumbImg"]),
                    title                  : to_string(&pin["title"]),
                    pano_ticker_msg        : to_string(&pin["panoTickerMsg"]),
                    google_maps_embed_pano_url : {
                        let google_maps_embed_pano_url = &pin["googleMapsEmbedPanoUrl"];
                        if google_maps_embed_pano_url==&json::JsonValue::Null { None }
                        else {
                            let mut google_maps_embed_pano_url_vec = vec!();
                            if google_maps_embed_pano_url.is_array() {
                                for i in 0..google_maps_embed_pano_url.len() {
                                    google_maps_embed_pano_url_vec.push(to_string(&google_maps_embed_pano_url[i]).unwrap());
                                }
                            } else {
                                google_maps_embed_pano_url_vec.push(to_string(google_maps_embed_pano_url).unwrap());
                            }
                            Some(google_maps_embed_pano_url_vec)
                        }
                    },
                    lightbox_media_source : to_string(&pin["lightboxMediaSource"]),
                    url                    : to_string(&pin["url"]),
                    created_at             : to_string(&pin["createdAt"]),
                    hidden                 : if let Some(b_v) = pin["hidden"].as_bool() { Some(b_v) } else {None}
                }),
                "rumored" => match to_string(&pin["pinTypeOverride"]) {
                    Some(_) => SpideyPinType::Rumored( RumoredPinType::ConfirmedRumoredPin( ConfirmedRumoredPin { // pin_type_override
                        card_thumb_img     : to_string(&pin["cardThumbImg"]),
                        image_src          : to_string(&pin["imageSrc"]),
                        lightbox_video_src: to_string(&pin["lightboxVideoSrc"]),
                        lightbox_images    : {
                            let lightbox_images = &pin["lightboxImages"];
                            if lightbox_images.is_array() {
                                Some(lightbox_images.members().map(|s|to_string(s).unwrap()).collect::<Vec<_>>())
                            } else { None }
                        },
                        location           : to_string(&pin["location"]),
                        display_location   : to_string(&pin["displayLocation"]),
                        title              : to_string(&pin["title"]),
                        url                : to_string(&pin["url"]),
                        created_at         : to_string(&pin["createdAt"]),
                        fan_x_handle       : to_string(&pin["fanXHandle"]),
                        x_msg              : to_string(&pin["x_msg"]),
                        hidden             : if let Some(b_v) = pin["hidden"].as_bool() { Some(b_v) } else { None }
                    })),
                    None    => SpideyPinType::Rumored( RumoredPinType::RumoredPin( RumoredPin {
                        card_thumb_img     : to_string(&pin["cardThumbImg"]),
                        image_src          : to_string(&pin["imageSrc"]),
                        lightbox_video_src: to_string(&pin["lightboxVideoSrc"]),
                        lightbox_images    : {
                            let lightbox_images = &pin["lightboxImages"];
                            if lightbox_images.is_array() {
                                Some(lightbox_images.members().map(|s|to_string(s).unwrap()).collect::<Vec<_>>())
                            } else { None }
                        },
                        location           : to_string(&pin["location"]),
                        display_location   : to_string(&pin["displayLocation"]),
                        title              : to_string(&pin["title"]),
                        url                : to_string(&pin["url"]),
                        created_at         : to_string(&pin["createdAt"]),
                        fan_x_handle       : to_string(&pin["fanXHandle"]),
                        x_msg              : to_string(&pin["x_msg"]),
                        hidden             : if let Some(b_v) = pin["hidden"].as_bool() { Some(b_v) } else { None }
                    })),
                },
                _ => SpideyPinType::None
            };
    
            let pin_struct = SpideyPin {
                id  : to_string(&pin["id"]).unwrap(),
                lng : pin["lng"].as_f32().unwrap(),
                lat : pin["lat"].as_f32().unwrap(),
                data: pin_data
            };
    
            all_pins.push(pin_struct)
        }

        Pins {
            hovered_pin_id: None,
            all_pins: all_pins,
            visible_pins_id: vec!(),
            normalized_visible_pins: HashMap::new()
        }
    }

    pub fn transform_visible_pins_to_buffer(&mut self, width: f32, height: f32, columns: f32, rows: f32, zoom: u32, center_tile_pos: (f32, f32), pixel_scale: f32, pin_buffer: &mut buffer::Buffer) {
        let pixel_to_col_ratio = columns / width;
        let pixel_to_row_ratio = rows / height;
    
        let mut visible_pins:HashMap<(u32, u32), Vec<String>> = HashMap::new();

        for pin in &self.all_pins {
            let pin_tile_pos = ll_to_tile_pos(zoom, pin.lat, pin.lng);
            let relative_pos = (pin_tile_pos.0 - center_tile_pos.0, pin_tile_pos.1 - center_tile_pos.1);
            let relative_pos = (relative_pos.0*pixel_scale, relative_pos.1*pixel_scale);
            let space_between_pin_and_border = (width/2.0 + relative_pos.0, height/2.0 + relative_pos.1);
            // rmv this condition and get all the points in the corner kinda like can be used to
            // show that there is a point in that direction..
            if space_between_pin_and_border.0 > 0.0 && space_between_pin_and_border.1 > 0.0 && space_between_pin_and_border.0 < width && space_between_pin_and_border.1 < height {
                let pin_term_pos = (space_between_pin_and_border.0*pixel_to_col_ratio, space_between_pin_and_border.1*pixel_to_row_ratio);
                let pin_term_pos = (pin_term_pos.0 as u32, pin_term_pos.1 as u32);

                let v_v = visible_pins.entry(pin_term_pos).or_insert(vec!());
                v_v.push(pin.id.clone());
            }
        }
        self.normalized_visible_pins = visible_pins.clone();

        let mut visible_pins_id = vec!();
        for (term_pos, pin_ids) in visible_pins {
            // TODO: atm choosing the last pin but later somehow get mode
            let last_pin_data = &self.all_pins.iter().find(|p| p.id==pin_ids[pin_ids.len()-1]).unwrap();

            let color = match last_pin_data.data {
                SpideyPinType::WatchParty(_)  => (255, 0, 0),
                SpideyPinType::Trailer(_)     => (255, 255, 255),
                SpideyPinType::Confirmed(_)   => (0, 128, 0),
                SpideyPinType::Rumored(ref r) => match r {
                    RumoredPinType::RumoredPin(_) => (0, 0, 255),
                    RumoredPinType::ConfirmedRumoredPin(_) => (56, 93, 56)
                },
                SpideyPinType::None => (0, 0, 0)
            };
            let is_hovered_pin = self.hovered_pin_id == Some(last_pin_data.id.clone());
            visible_pins_id.push(last_pin_data.id.clone());
            pin_buffer.append('●', term_pos, color, is_hovered_pin);
        }

        // TODO: problem - its shuffling visible pins id every time its rendered
        // using a cheap technique atm - check if elements are same if yes, no change
        if !self.are_vec_same(&self.visible_pins_id, &visible_pins_id) || self.visible_pins_id.len() == 0 {
            self.visible_pins_id = visible_pins_id;
        }
    }

    fn are_vec_same (&self, vec1: &Vec<String>, vec2: &Vec<String>) -> bool {
        for i in vec1 {
            if !vec2.contains(i) {
                return false
            }
        }
        true
    }

    pub fn increament_hovered_pin_id(&mut self) -> String {
        let current_hovered_pin_id = if let Some(ref hovered_pin) = self.hovered_pin_id {
            let prev_sl_idx = self.visible_pins_id.iter().position(|p| p==hovered_pin).unwrap();

            if prev_sl_idx < self.visible_pins_id.len() - 1 {
                &self.visible_pins_id[prev_sl_idx + 1]
            } else {
                &self.visible_pins_id[0]
            }
        } else {
            &self.visible_pins_id[0]
        };

        current_hovered_pin_id.to_string()
    }
}

fn ll_to_tile_pos(zoom: u32, lat: f32, lon: f32) -> (f32, f32) {
    let lat_rad = lat.to_radians();
    let n = 2_u32.pow(zoom) as f32; // n*n is number of tiles
    let x_tile = n * ((lon + 180.0) / 360.0);
    let y_tile = n * (1.0 - ((lat_rad.tan() + (1.0/lat_rad.cos())).ln() / PI)) / 2.0;

    (x_tile, y_tile)
}


