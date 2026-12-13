## Headless Spidey Tracker

[This](https://spideytracker.net/intl/in/) but for terminal

### Tasks:
- [x] Interactive map:
- [x] Identify and fetch all the datas spideytracker.net using
- [x] Show the pins in map
    - [x] Show the pin normal
    - [x] Give diff clrs
    - [x] Make pins selectable
- [ ] Pin Panel:
    - [ ] Pin can be normalized, if yes, we can do these:
        - [ ] zoomin in that direction and stop just before the pins go outside window, then let one select which pin. If we have done max zoom in still the selected pin is normalized one, show list of those in right side.
        - [ ] OR just show the list of normalized in right side
    - [ ] Show the panel in rightside
    - [ ] Close it through Esc
- [ ] Better UI as in show loading when loading map etc as it is in the site
- [ ] Optimize
    - [ ] Event change as pin change - no need to full render
    - [ ] Read tile files
    - [ ] Transform _ to buffer
    - [ ] Buffer rendering
