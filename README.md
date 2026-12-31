# Jogakbo: a tile dock for your terminal

[English](README.md) · [Español](README.es.md) · [한국어](README.ko.md)

![The dock: a tile is moved and the theme changes. The data is made up](docs/demo.gif)

Shows at a glance what is happening on your PC. The name comes from the
[jogakbo](https://en.wikipedia.org/wiki/Jogakbo) (조각보), the Korean patchwork cloth. It is a
single program of about 3 MB, written in Rust, and it can be used in two ways:

- **In a terminal**, on the same PC. To see it on another screen, such as a tablet used as an
  extra monitor, drag the window there and make it full screen.
- **On the whole screen of another device** with Linux: a tablet, a phone, a Raspberry Pi or an
  old laptop. It draws straight to the screen, without a desktop.

![Dock on 1280×800](docs/dock.png)

- **Claude** (1 tile): what Claude Code, [or another AI](#claude-and-other-ais), is doing on the PC.
- **Music** (2×2): the cover, in pixels or sharp depending on the [theme](#themes), of what is playing in Spotify or the browser.
- **Weather** (1 tile): the temperature and conditions shown by the Windows taskbar, with
  an animated icon, without asking any other service. On Linux, that of [your city](#on-linux).
- **Messages** (1 tile): the latest WhatsApp or Discord notification: the app,
  who it is from and how many there are.
- **PC** (1 tile): CPU and memory in use. Touch it to see which programs use the most; the PC only looks
  for them, and sends their names to your dock, while you are seeing them.
- **Volume** (2×1): a bar for the PC and another for the program that plays: Spotify, or the
  browser with YouTube or Netflix.
- **Microphone** (1 tile): whether some program is listening to you and whether it is muted. Waves
  come out of it only while you talk.
- **Pet** (2×1): a cat that [dances each style of music in its own way](#the-cat), sleeps from 22 to 7 h and
  opens an umbrella when it rains.
- **Whatever you want**: clocks, timers, disks, [your own buttons](#your-own-buttons), scripts and
  [plugins](#plugins), without touching the code.

![Claude states](docs/claude.png)

![Weather states](docs/weather.png)

![Messages tile, with made-up names](docs/messages.png)

![Pet and PC](docs/pet.png)

## Where it works

| | |
|---|---|
| Processor | 64-bit ARM, 32-bit ARMv7 or 64-bit PC |
| In a terminal | Windows and Linux: everything. macOS: opens, but only Claude works; untested |
| On the whole screen | Linux with `/dev/fb0`, with systemd or OpenRC |
| Screen | Any size and rotation, 16, 24 or 32 bits. Music needs 380×410 |
| Languages | English, Spanish and Korean |
| Sending PC | Windows or Linux |

Used on a Huawei MediaPad T3 8. Version 0.2 was tested in virtual machines with Debian 13
and Alpine 3.22; the 0.6 packages, only installing, updating and removing them in containers. On Linux,
the desktop data was tried on Ubuntu 26.04 with KDE Plasma and PipeWire; sending to a device, only with a
simulated connection. Android does not work: the device must run Linux, for example
[postmarketOS](https://postmarketos.org).

## Install

On Windows, in PowerShell:

```
irm https://raw.githubusercontent.com/OscarMinjarez/jogakbo/main/install.ps1 | iex
```

On Linux and macOS, to see it in the terminal:

```
curl -fsSL https://raw.githubusercontent.com/OscarMinjarez/jogakbo/main/install.sh | sh
```

For the whole screen of another device, see [below](#install-on-another-device).

**New versions.** Once a day the dock asks GitHub which one is the latest and, if there is a new
one, says so above the tiles. `jogakbo update` installs it (`sudo jogakbo update` on a device).
Nothing is installed on its own, and nothing about you is sent. To stop looking: `updates = no`
in `jogakbo.conf`.

## In a terminal

```
jogakbo          # q quits
```

On Windows and Linux, the dock itself reads the music, weather, messages and usage while it is open. You
need a terminal with sixel, such as Windows Terminal 1.22 or later, or Konsole; 130×44 shows all the tiles
and in smaller windows only those that fit are shown. Other terminals get a version with only
music and Claude, made of colored blocks.

For Claude, `jogakbo hooks claude` shows what to add to `~/.claude/settings.json`; it needs bash, which on
Windows comes with Git. The settings go in `%LOCALAPPDATA%\jogakbo\jogakbo.conf` on Windows and
`~/.local/state/jogakbo/jogakbo.conf` on Linux; `scripts/jogakbo.conf` is an example.

### Claude and other AIs

`jogakbo hooks NAME` shows what to add, and to which file, for `claude`, `codex`, `gemini`, `copilot`, `cursor` and
`qwen`. Codex also asks you to approve them, with `/hooks`. Each one has the mascot in its own color; with several at
the same time, the one that needs you goes first.

Any other program can say what it is doing with a command; `jogakbo hooks` shows it. For example, with Aider:

```
aider --notifications-command "bash ~/.local/state/jogakbo/claude-hook.sh aider waiting"
```

Only that of Claude Code was tried with the program itself; the others follow their documentation.

### On Linux

Nothing has to be configured except the weather:

- **Music**: any player that the desktop can control (MPRIS), browsers included. The covers that are
  on the Internet, such as those of Spotify, are downloaded from there.
- **Volume and microphone**: with `pactl`, which works with PipeWire and PulseAudio. If it is missing, install
  `pulseaudio-utils` (`libpulse` on Arch). To move with your voice, the dock measures how loud the microphone
  is, only while another program is already listening and it is not muted. The sound is not stored or sent.
- **Messages**: the notifications that arrive while the dock is open, from the programs or from their
  pages in Chrome, Brave and similar browsers. The dock sees all the notifications of the desktop to find
  them, and only keeps the app, the name and the time.
- **Weather**: write `city = Guadalajara`, or `city = 20.67,-103.35`, in `jogakbo.conf`. It comes from
  [Open-Meteo](https://open-meteo.com), so the city is sent there; without it, nothing is asked. For
  Fahrenheit, `fahrenheit = yes`.

### Lyrics

Press `l`, or choose **Size and theme** in an empty place, to show or hide them (`lyrics = yes` in `jogakbo.conf`). The lyrics of the songs of Spotify go over the
cover, line by line, if the tile is at least two rows high. They come from
[LRCLIB](https://lrclib.net), so the title, the artist and the length of each song are sent there;
that is why they are off until you turn them on. What plays in the browser is never sent.
If they have no times for a song, several lines are seen at once, under "Approximate lyrics".

They can also have a **tile of their own**, with more lines and the main color of the cover behind: touch an empty
place and choose **Lyrics**, or write its place, as in `lyrics_tile = 3,3 3x2`.
Touch that tile to make all the lyrics go a bit sooner or later (`lyrics_offset`, in seconds).

With `lyrics_backup = yes`, the songs whose times LRCLIB does not have are also looked for in
[lrcmux](https://lrcmux.dev) (Deezer, KuGou and YouTube Music), [lrc.red](https://lrc.red) and NetEase Cloud Music, so they are sent there too.

### The cat

It has 37 ways of dancing, with their clothes and their stage: rock, punk, banda, norteño, mariachi, corridos, ballads,
salsa, bachata, reggaeton, samba, flamenco, tango, Bollywood, disco, funk, jazz, lo-fi, songs for children... The groups of K-pop of men and those of women also dance in different ways.

| K-pop | Banda | Disco |
|:---:|:---:|:---:|
| ![The cat dances K-pop with a pink bow and skirt, among hearts](docs/cat-kpop.gif) | ![The cat dances banda with a white hat and a red jacket](docs/cat-banda.gif) | ![The cat dances disco with an afro, under a mirror ball](docs/cat-disco.gif) |

| Norteño | Flamenco | Bollywood |
|:---:|:---:|:---:|
| ![The cat plays the accordion with a black hat, under a string of lights](docs/cat-norteno.gif) | ![The cat dances flamenco in a theater, with a red dress and a fan](docs/cat-flamenco.gif) | ![The cat dances with a turban in front of a palace, among falling flowers](docs/cat-bollywood.gif) |

![The dances and the holidays of the cat](docs/cat.png)

It dances to the beat: its steps land on it, it only sways in the quiet parts, and it gives everything in the
loudest ones. The bars over the cover move with the song too. For that, on Windows the dock reads how loud
the player is, the same number that the volume mixer shows; the sound itself is never heard, recorded or
sent. Elsewhere, both follow the usual tempo of the style.

With the [lyrics](#lyrics) on, it also sings: its mouth moves with the syllables of each line, and in the parts without a voice it
lowers the microphone, or plays the trumpet or the harmonica. Songs whose lyrics have no times are sung without following them.

It reacts to the song and to you:

- When the song gets loud all of a sudden, it leaps among lights and confetti; when it ends, it bows; and it holds the long notes with its head back.
- In a duet there are two cats that take turns to sing, and in the groups of K-pop there are three if the tile is at least two places wide.
- Touch it with the beat while it dances: it spins, and after four times in a row it puts on its sunglasses.
- Some songs have their own famous steps, right when their words are sung if the lyrics have times: What is Love?, TT, Cheer Up, Gee, Sorry Sorry, DDU-DU DDU-DU, Gangnam Style, Macarena, Payaso de Rodeo, Aserejé, Y.M.C.A., Thriller, Stayin' Alive, Billie Jean, Smooth Criminal and Single Ladies. "What is Love?" follows its whole choreography, from the first beat to the last one, also with the video of the dance.
- It welcomes your favorite songs, those that you have heard the most. The titles are only kept in this device, in `songs.json`, next to `jogakbo.conf`; `favorites = no` turns it off.

It knows more than 600 artists without asking anybody. For the others, choose **Size and theme** in an empty place and turn on
the dances by style (`style_search = yes` in `jogakbo.conf`): the title and the artist of the songs of Spotify that it does not
know are sent to the search of Apple Music. That is why it is off until you turn it on. What plays in the browser is never sent.

Where it lives changes with the four seasons (`hemisphere = south` turns them around) and with the holidays: those of almost
everywhere and those of the language, Mexico with Spanish and Korea with Korean. `holidays = mx, kr` chooses them, and
`holidays = no` removes them.

## Touch it

With a finger on a touch screen, or with the mouse in a terminal that shows images:

| | |
|---|---|
| Tap | The cat, the weather and Claude react. Music: the buttons go to the previous song, pause or go to the next one, and the cover opens Spotify (or pauses the browser). Messages: opens WhatsApp or Discord. PC: shows the programs that use the most memory or CPU, with a button that opens the task manager. Volume: the percentage mutes. Microphone: mutes it for every program, or opens it |
| Slide on a volume bar | Changes the volume |
| Drag a tile | Moves it; the ones in its way make room |
| Hold it still for half a second | A border appears: drag a side or a corner to change its size, or press the X to hide it. The pencil of your own tiles changes their options. Touch outside to finish |
| Tap an empty place | Choose what goes there: a tile that was removed or [one of yours](#your-own-tiles) |

Keys in the terminal: `a` adds a tile, `g` chooses how many there are, `t` changes the theme, `l` shows the lyrics, arrows or `+` and `-` for the volume, `m` mutes, space pauses, `n` and `b`
change the song. Places and sizes are saved in `jogakbo.conf`. Music, volume and
opening programs need a PC with Windows or Linux.

### How many tiles

By default there are as many as fit. To always have the same ones, press `g`, or hold a tile and touch the
grid in its corner, and choose the columns and rows: the dock grows or shrinks to fill the window or
the screen. It is saved as `grid = 7x4` (columns x rows) in `jogakbo.conf`. With fewer places, the tiles
that do not fit are hidden, and they come back when there is room.

### Themes

![Four themes](docs/themes.png)

Press `t`, or choose **Size and theme** in an empty place. There are six: Pixels (the usual one), Smooth, Light, Nord,
Candy and Amber. **New theme** starts as a copy of the current one, and shows how it looks while you change
its colors, corners, letters (any `.ttf` or `.otf`) and style: smooth or made of pixels.

Each one is a file in the folder `themes`, next to `jogakbo.conf`. What is missing comes from the rest:

```
title = Forest
style = smooth
corners = 20
font = /usr/share/fonts/MyFont.ttf
page = #0b120d
background = #16211a
text = #c5d1c4
accent = #e0a458
```

The other colors are `empty`, `ground`, `border`, `gray`, `bright`, `green`, `yellow` and `red`. If you edit the file, the dock
changes at once. With a smooth style, the player, the weather, the messages, the microphone and the icons of
your buttons are drawn with curves, and the cover is sharp; Claude and the cat are always made of pixels, and your images stay as they are.

### Your own tiles

Tap an empty place, or press `a`, and choose a clock, a timer, the free space of a disk or a command of your
own: it is added at once, and its pencil changes its options. Holding the tile shows the pencil again. The X only hides a tile: it can be put back
from any empty place. Each one is a file in the folder `tiles`, next to `jogakbo.conf`,
which can also be written by hand; the dock notices it by itself:

```
title = Disk
source = disk /
show = bar
color = green
every = 60
```

`source` is `clock`, `timer MINUTES`, `disk FOLDER`, `button`, `script COMMAND` or one of your [plugins](#plugins); `show` is `number` or `bar`; the colors are
`white`, `accent`, `green`, `yellow`, `orange`, `red`, `pink` and `blue`, or any other as `#rrggbb`; `every` is in seconds and only for scripts and plugins.

A **script** is any command: what it writes is what the tile shows. A line of text is enough
(`echo 42`), and a second one goes below. With JSON it can say more, and everything is optional:

```
{"value": "3/3", "detail": "All good", "bar": 100, "color": "green", "title": "Tests"}
```

It starts in the folder `tiles`, and touching its tile runs it again. It only runs while its tile is seen, for
10 seconds at most, and never twice at once. Scripts run with your permissions: read those of others
before using them. [`scripts/tiles/github.sh`](scripts/tiles/github.sh) is an example.

On the screen of another device there are no scripts and no buttons that open or run something, and titles cannot be written; the rest works.

### Your own buttons

Choose **Button** in an empty place: an image, and what happens when it is touched.

- **Image**: one of the icons, or a PNG of yours. Drop the file on the terminal while you choose, or copy it to
  `tiles/images`. A strip of squares is taken as an animation, which moves always or only when touched.
- **Pressed image**: another one while it is touched and until what it does has ended. Without it, the button sinks.
- **When touched**: choose one or several actions, one after another: each starts when the one before ends well. The border turns
  green if it went well and red if it failed. **Ask first** needs a second touch, for things like turning off the PC.

```
title =
source = button
image = lamp.png
pressed = lamp-on.png
tap = run ~/bin/lamp.sh
```

`image` is a file or `icon NAME`; `frames` is how many there are (`8`, or `4x2` in columns and rows); `speed`, from 1 to 5
for each second; `play` is `always` or `touch`; and `confirm = yes`.
Without a title, the image fills the tile. `tap` is one of these, and `tap2` to `tap5` are what follows:

| | |
|---|---|
| `open ADDRESS` | a page, a file or a program |
| `run COMMAND` | any command |
| `music play`, `next` or `previous` | the music |
| `volume up`, `down` or `mute` | the volume of the PC |
| `mic` | mutes the microphone, or opens it |
| `theme NAME` | another theme; without a name, the one that follows |
| the name of a plugin | what it does |

Other tiles can have a `tap` too, except timers. A script can also choose its image, for example to show whether a lamp is on:
`{"value": "On", "image": "lamp.png", "frame": 1}`. It runs again when the `tap` ends.

### Plugins

A plugin is a new kind of tile, a new action, or both, with its own options in the menus. It is a file in the folder `plugins`,
next to `jogakbo.conf`, and there is nothing to compile. For example, `plugins/lamp.conf`:

```
title = Lamp
icon = drop
show = ./lamp.sh state "$room"
run = ./lamp.sh toggle "$room"
every = 30
ask = room
room = Room
room.options = kitchen, bedroom
```

- `show` is what the tile shows, with the same rules as a script; `run` is what is done when a tile is touched. With both,
  touching the tile does it.
- `ask` has the names of what is chosen in each tile. For each one: `NAME` is how it is called on the screen, `NAME.example`,
  `NAME.usual` and, to choose instead of writing, `NAME.options`.
- What is chosen arrives as variables (`$room`, or `%room%` on Windows). In `sh`, write them between double quotes.
- Commands start in the folder `plugins`. `icon` is one of the icons or a PNG of `tiles/images`.

[`scripts/plugins`](scripts/plugins) has two: a service of Linux and the temperature of a city. They run with your
permissions: read those of others before using them.

## Install on another device

On that device, which must have Linux:

```
curl -fsSL https://raw.githubusercontent.com/OscarMinjarez/jogakbo/main/install.sh | sudo sh -s -- --screen USER
```

`USER` is the one the PC will log in as over SSH; it is added to the `jogakbo` group. If a
desktop is running, the dock is installed but not started.

Size, rotation and the place of each tile are detected automatically. Change them in
`/etc/jogakbo.conf`. To remove it:
`sudo sh /opt/jogakbo/install-local.sh --remove`, or `sudo apt remove jogakbo` if it came from a `.deb`.

| | |
|---|---|
| `jogakbo` | view it in the terminal (for example `ssh -t user@ip jogakbo`); `q` quits |
| `jogakbo info` | which screen is detected and where each tile goes |
| `jogakbo simulate 1920x1080 output.png` | image of how it would look on another screen |

### Brightness

The light of the screen uses much more than the dock. In `/etc/jogakbo.conf`, for example:

```
brightness = 30
night_brightness = 8
```

They go from 1 to 100; night is from 22 to 7. Without these lines the light is not changed. The dock never turns the screen off:
that is up to the system. If the system does it, the dock leaves it off and draws less.

### In a terminal

A terminal with sixel (Windows Terminal 1.22 or later) shows an **exact copy** of the screen
if the window is big enough: 128×42 for 1280×800. Otherwise you get a version made of
colored blocks.

### Language

Set `language = en`, `es` or `ko` in `/etc/jogakbo.conf` and restart the `jogakbo` service. With
`auto` it uses the system language, or English. Weather, song titles and names arrive in
the language of the PC; the weather is translated if it differs from the one of the dock.
To add a language, see `src/lang/texts.rs`.

## Send data from the PC to the device

The device must accept SSH connections.

1. On the PC, only once: `jogakbo connect`. It looks for the docks in your network (version 0.8.1 or later) and
   connects the one you choose. The first time it asks for its user and password, which goes to `ssh` and is not kept:
   later it enters with your SSH key, which is created if you have none.
2. Nothing else to do: the data is sent by itself, without a window, also when the PC starts and after an
   update. What is touched there comes back too. If the device gets another address, it is looked for again, and it
   only gets data if it has the same key as before.
3. Claude and other AIs: [the same](#claude-and-other-ais) as in a terminal.

`jogakbo auto` says whether it is sending, and `jogakbo auto off` turns it off. On Windows it is also in Settings > Apps >
Startup. If the dock is not found, use `jogakbo connect user@ip`; the device answers on port 48651/udp, which the installer
opens where there is `/etc/nftables.d`, as in postmarketOS. In other firewalls it has to be opened by hand.

On Windows, the widgets button must be visible on the taskbar for the weather. For messages, the app must show notifications.

Data travels over SSH. From Claude and other AIs only their name, a session code, the kind of activity and the time are
sent: never messages, commands or files. From music, the title, artist, progress and cover of
**any** audio in the browser are sent, not just YouTube. From messages, the app, how many
there are, and the name and time of the last one: never the text.

## Build

Do you want to help? [`CONTRIBUTING.md`](CONTRIBUTING.md) says how; for a theme or a plugin you do not need Rust.

```
sh build.sh             # one executable per processor, in bin/
sh build.sh x86_64-pc-windows-gnu   # bin/jogakbo.exe
sh package.sh           # everything that a release has, in dist/
cargo test
bash scripts/install.sh    # from the PC: installs on the device of tablet.txt, logging in as root
```

To add a piece to the program itself: what a tile shows is a type with the trait `Source` in `src/tiles/custom/sources`,
and what it does, one with the trait `Action` in `src/tiles/custom/actions`. Each one declares its options and goes in the list
of its `mod.rs`; the menus, the files and the pictures come from there. A theme is a file in `themes` and its line in
`src/graphics/theme.rs`.

To publish a version, change it in `Cargo.toml` and push a tag with the same number, such as
`v0.6.0`: GitHub builds it and everyone who has an older one gets the notice.

License: MIT. Fonts: Terminus Font for Latin, GNU Unifont for Korean and Inter for the smooth themes, all under the SIL Open Font
License (`fonts/OFL.txt`). `fonts/hangul.py` generates the Korean one. Icons of the smooth themes: Phosphor Icons, MIT (`fonts/PHOSPHOR.txt`).
