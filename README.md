## Headless Spidey Tracker

**[This](https://spideytracker.net/intl/in/) but for terminal**

[<img src="demo.svg">](https://asciinema.org/a/1276989)

### Current features -
- An Interactive Map
- Pins showcasing places that has sightings of Spider Man.
- Each visible pin can be normalized version of many hence when selected, you need to select which specific pin
- View Each Pin data like time, title, images url, social media url etc.
- If image src is available, view pixelerated image

### Installation and Play
- Git clone this repo or download the source code given below and unzip
- `cd headless_spidey_tracker`
- Add `MAPTILER_API_KEY` as Environment Variable (`export MAPTILER_API_KEY=VALUE` for linux and Mac) <- Ask me in [email](mailto:sakg.dev.14@gmail.com) if u don't have api key
- `cargo run` and Enjoy hunting down the Spidey!!

### Controls -
- `Arrow Keys` or `hjkl` for Map Movement.
- `Tab` for selecting different *Normalized Pins* then Enter for selecting one
- `Arrow Up`/`Down` or `k` `j` for navigating through the list of Pins then `Enter` for Selecting
- Esc for closing the Right Panel

### Note: 
- If you want to test it out, you need Map Tiler API Key, you can get free trial one, if you donot want to signup, email at [here](mailto:sakg.dev.14@gmail.com) and i will slide you one :)
- It hasn't been fully tested so if it crashes and your terminal freezes, press `CTRL C` then `reset` to reset the terminal
- It doesnot work without internet connection as it is needed for fetching data and map tiles.
- Current version hasn't been optimized much hence expect some latency when move the map.

### AI USAGE
NONE
