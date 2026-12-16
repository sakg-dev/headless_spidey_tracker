## Headless Spidey Tracker

[This](https://spideytracker.net/intl/in/) but for terminal

### Tasks:
- [x] Interactive map:
- [x] Identify and fetch all the datas spideytracker.net using
- [x] Show the pins in map
    - [x] Show the pin normal
    - [x] Give diff clrs
    - [x] Make pins selectable
- [x] Pin Panel:
    - [x] Show the list of pins that were normalized
    - [x] When clicked show the pin data
    - [x] Implement seperate frontend controls like Esc in specific pin for going back to list then rmv panel
- [x] Fix unexpected bugs
- [ ] Better UI
    - [ ] Panel:
        - [ ] ListOfPin: Better
        - [ ] PinView:
            - [x] Make text selectable to inside only
            - [ ] Render image if possible and Better
    - [ ] Intro: initiailizing and sm texts and spider man also sound(is possible)
    - [ ] Layout: a box for map and other stuff, outside, have a continuos text, spider man etc..
- [ ] Optimize
    - [ ] Event change as pin change - no need to full render
    - [ ] Read tile files
    - [ ] Transform _ to buffer
    - [ ] Buffer rendering
