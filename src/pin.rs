use json;

#[derive(Debug)]
pub struct WatchPartyPin {
    pub id                    : Option<String>,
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
    pub lat                   : Option<f32>,
    pub lng                   : Option<f32>,
    pub title                 : Option<String>,
    pub url                   : Option<String>,
    pub created_at            : Option<String>,
    pub hidden                : Option<bool>
}

#[derive(Debug)]
pub struct TrailerPin {
    pub id                    : Option<String>,
    pub image_src             : Option<String>,
    pub card_thumb_img        : Option<String>,
    pub lat                   : Option<f32>,
    pub lng                   : Option<f32>,
    pub title                 : Option<String>,
    pub trailer_src           : Option<String>,
    pub url                   : Option<String>,
    pub created_at            : Option<String>
}

#[derive(Debug)]
pub struct ConfirmedPin {
    pub id                     : Option<String>,
    pub image_src              : Option<String>,
    pub card_thumb_img         : Option<String>,
    pub lat                    : Option<f32>,
    pub lng                    : Option<f32>,
    pub title                  : Option<String>,
    pub pano_ticker_msg        : Option<String>, 
    pub google_maps_embed_pano_url : Option<Vec<String>>, // in og data, we had str and arr, here we make arr only(normalize kinda)
    pub lightbox_media_source : Option<String>,
    pub url                    : Option<String>,
    pub created_at             : Option<String>,
    pub hidden                 : Option<bool>
}

#[derive(Debug)]
pub struct RumoredPin {
    pub id                    : Option<String>,
    pub card_thumb_img        : Option<String>,
    pub image_src             : Option<String>,
    pub lightbox_video_src   : Option<String>,
    pub lightbox_images      : Option<Vec<String>>,
    pub location              : Option<String>,
    pub display_location      : Option<String>,
    pub lat                   : Option<f32>,
    pub lng                   : Option<f32>,
    pub title                 : Option<String>,
    pub url                   : Option<String>,
    pub created_at            : Option<String>,
    pub fan_x_handle          : Option<String>,
    pub x_msg                 : Option<String>,
    pub hidden                : Option<bool>
}

#[derive(Debug)]
pub struct ConfirmedRumoredPin {
    pub id                    : Option<String>,
    pub card_thumb_img        : Option<String>,
    pub image_src             : Option<String>,
    pub lightbox_video_src    : Option<String>, // NOTE: this, next and last is not found in the data still kept as it might be
    pub lightbox_images       : Option<Vec<String>>,
    pub location              : Option<String>,
    pub display_location      : Option<String>,
    pub lat                   : Option<f32>,
    pub lng                   : Option<f32>,
    pub title                 : Option<String>,
    pub url                   : Option<String>,
    pub created_at            : Option<String>,
    pub fan_x_handle          : Option<String>,
    pub x_msg                 : Option<String>,
    pub hidden                : Option<bool>
}

// Later_TODO: or make a single struct and say is_confirmed and other stuff?
#[derive(Debug)]
pub enum RumoredPinType {
    RumoredPin(RumoredPin),
    ConfirmedRumoredPin(ConfirmedRumoredPin) // was rumored but now confirmed sob
}

#[derive(Debug)]
pub enum SpideyPin {
    WatchParty(WatchPartyPin),
    Trailer(TrailerPin),
    Confirmed(ConfirmedPin),
    Rumored(RumoredPinType),
    None
}

fn to_string(v: &json::JsonValue) -> Option<String> {
    let s = v.as_str();
    if let Some(s) = s {
        return Some(s.to_string());
    }
    None
}

pub fn parse_json(json_str: String) -> Vec<SpideyPin> {
    let data_json = json::parse(&json_str).unwrap();

    let mut spidey_pins: Vec<SpideyPin> = vec!();
    for pin in data_json["spideyPins"].members() {
        let pin_type = pin["pinType"].as_str().unwrap();
        let pin = match pin_type {
            "watchParty" => SpideyPin::WatchParty( WatchPartyPin {
                id                    : to_string(&pin["id"]),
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
                lat                   : pin["lat"].as_f32(),
                lng                   : pin["lng"].as_f32(),
                title                 : to_string(&pin["title"]),
                url                   : to_string(&pin["url"]),
                created_at            : to_string(&pin["createdAt"]),
                hidden                : if let Some(b_v) = pin["hidden"].as_bool() { Some(b_v) } else {None}
            }),
            "trailer" => SpideyPin::Trailer( TrailerPin {
                id                    : to_string(&pin["id"]),
                image_src             : to_string(&pin["imageSrc"]),
                card_thumb_img        : to_string(&pin["cardThumbImg"]),
                lat                   : pin["lat"].as_f32(),
                lng                   : pin["lng"].as_f32(),
                title                 : to_string(&pin["title"]),
                trailer_src           : to_string(&pin["trailerSrc"]),
                url                   : to_string(&pin["url"]),
                created_at            : to_string(&pin["createdAt"])
            }),
            "confirmed" => SpideyPin::Confirmed( ConfirmedPin {
                id                     : to_string(&pin["id"]),
                image_src              : to_string(&pin["imageSrc"]),
                card_thumb_img         : to_string(&pin["cardThumbImg"]),
                lat                    : pin["lat"].as_f32(),
                lng                    : pin["lng"].as_f32(),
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
                Some(_) => SpideyPin::Rumored( RumoredPinType::ConfirmedRumoredPin( ConfirmedRumoredPin { // pin_type_override
                    id                 : to_string(&pin["id"]),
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
                    lat                : pin["lat"].as_f32(),
                    lng                : pin["lng"].as_f32(),
                    title              : to_string(&pin["title"]),
                    url                : to_string(&pin["url"]),
                    created_at         : to_string(&pin["createdAt"]),
                    fan_x_handle       : to_string(&pin["fanXHandle"]),
                    x_msg              : to_string(&pin["x_msg"]),
                    hidden             : if let Some(b_v) = pin["hidden"].as_bool() { Some(b_v) } else { None }
                })),
                None    => SpideyPin::Rumored( RumoredPinType::RumoredPin( RumoredPin {
                    id                 : to_string(&pin["id"]),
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
                    lat                : pin["lat"].as_f32(),
                    lng                : pin["lng"].as_f32(),
                    title              : to_string(&pin["title"]),
                    url                : to_string(&pin["url"]),
                    created_at         : to_string(&pin["createdAt"]),
                    fan_x_handle       : to_string(&pin["fanXHandle"]),
                    x_msg              : to_string(&pin["x_msg"]),
                    hidden             : if let Some(b_v) = pin["hidden"].as_bool() { Some(b_v) } else { None }
                })),
            },
            _ => SpideyPin::None
        };
        spidey_pins.push(pin)           
    }
    spidey_pins
}

