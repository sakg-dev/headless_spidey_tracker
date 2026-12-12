use std::{
    path::{PathBuf, Path},
    env,
    time::Duration,
    fs,
    io::Read
};
use downloader::{Download, downloader::Builder, Error as Dl_Error};
use reqwest;
use json;

fn get_env_var(name: &str) -> String {
    env::var(name).expect("Unable to get environment variable")
}

pub fn download_visible_tile_files(visible_tile_positions: &Vec<(u32, u32)>, zoom: u32, source: &str, dl_timeout: u64, parallel_dl_limit: u16) -> PathBuf {
    let key = get_env_var("MAPTILER_API_KEY");

    let mut visible_tile_files = vec!();
    for visible_tile_position in visible_tile_positions {
        let (x, y) = visible_tile_position;
        let url = format!("{source}/tiles/countries/{zoom}/{x}/{y}.pbf?key={key}");
        let file = Download::new(&url).file_name(Path::new(&format!("{x}-{y}.pbf")));
        visible_tile_files.push(file);
    }

    let dl_dir = create_and_get_dl_dir(zoom);
    let mut dl = Builder::default()
        .connect_timeout(Duration::from_secs(dl_timeout))
        .download_folder(&dl_dir)
        .parallel_requests(parallel_dl_limit)
        .build().unwrap();

    let file_responses = dl.download(&visible_tile_files).unwrap();
    for file_res in file_responses {
        match file_res {
            Ok(_) => (),
            Err(e) => match e {
                Dl_Error::Download(_d_s) => (), // eprintln!("!Alert: The tile file already exists: {}", d_s.file_name.into_string().unwrap()),
                _ => panic!("Unable to download the tile file")
            }
        }
    }
    dl_dir
}

pub fn files_in_dir(dir: PathBuf) -> Option<Vec<PathBuf>> {
    if dir.is_dir() {
        let files = fs::read_dir(dir).unwrap().into_iter().map(|f| f.unwrap().path()).collect::<Vec<_>>();
        Some(files)
    } else {
        None
    }
}

pub fn read_file(mut buf: &mut Vec<u8>, file_path: &PathBuf) {
    let mut file = fs::File::open(file_path).unwrap();
    file.read_to_end(&mut buf).unwrap();
}

pub fn create_and_get_dl_dir(zoom:u32) -> PathBuf {
    let dl_dir = env::home_dir().unwrap()
        .join(".headless_train")
        .join(format!("{zoom}"));

    if !fs::exists(&dl_dir).unwrap() {
        fs::create_dir_all(&dl_dir).unwrap();
    }

    dl_dir
}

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

pub fn download_spidey_pins(spidey_pins_source: &str) -> Vec<SpideyPin> {
    let res = reqwest::blocking::get(spidey_pins_source).unwrap();
    let data_json = json::parse(&res.text().unwrap()).unwrap();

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
