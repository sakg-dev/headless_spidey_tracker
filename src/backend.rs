use std::{
    path::{PathBuf, Path},
    env,
    time::Duration,
    fs,
    io::Read
};
use downloader::{Download, downloader::Builder, Error as Dl_Error};
use reqwest;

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

    let dl_dir = create_and_get_dl_dir(format!("{zoom}"));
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

pub fn create_and_get_dl_dir(dir: String) -> PathBuf {
    let dl_dir = env::home_dir().unwrap().join(".headless_spidey_tracker").join(dir);

    if !fs::exists(&dl_dir).unwrap() {
        fs::create_dir_all(&dl_dir).unwrap();
    }

    dl_dir
}

pub fn get_req(url: &str) -> String {
    let res = reqwest::blocking::get(url).unwrap();
    res.text().unwrap()
}

pub fn download_media_file(src: &str) -> PathBuf {
    let file_name = Path::new(src).file_name().unwrap();
    let file = Download::new(&src).file_name(Path::new(file_name));

    let dl_dir = create_and_get_dl_dir(String::from("media"));
    let mut dl = Builder::default()
        .connect_timeout(Duration::from_secs(4))
        .download_folder(&dl_dir)
        .parallel_requests(4)
        .build().unwrap();

    dl.download(&vec!(file)).unwrap();

    dl_dir.join(file_name)
}
