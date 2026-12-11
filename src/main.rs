mod map; use map::Map;
mod frontend; use frontend::Frontend;

fn main() {
    let mut frontend = Frontend::new();
    frontend.init();
    let map = Map::new();

    frontend.close();
}
