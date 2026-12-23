# Tile dock for the screen of any Linux device

[English](README.md) · [Español](README.es.md) · [한국어](README.ko.md)

Turns a tablet, phone, Raspberry Pi or old laptop running Linux into a desk dock that
shows what is happening on your PC. It is a single executable of about 1 MB, written in
Rust, that draws straight to the screen: no desktop or other programs needed.

![Dock on 1280×800](docs/dock.png)

- **Claude** (1 tile): what Claude Code is doing on the PC.
- **Music** (2×2): pixelated cover of what is playing in Spotify or the browser.
- **Weather** (1 tile): the temperature and conditions shown by the Windows taskbar, with
  an animated icon. No other service is queried.
- **Messages** (1 tile): the latest WhatsApp or Discord notification in Windows: the app,
  who it is from and how many there are.
- **PC** (1 tile): CPU and memory in use.
- **Pet** (2×1): a cat that dances to the music, sleeps from 22 to 7 h and opens an umbrella
  when it rains.

![Claude states](docs/claude.png)

![Weather states](docs/weather.png)

![Messages tile, with made-up names](docs/messages.png)

![Pet and PC](docs/pet.png)

## Where it works

| | |
|---|---|
| Processor | 64-bit ARM, 32-bit ARMv7 or 64-bit PC |
| System | Linux with `/dev/fb0`, with systemd or OpenRC |
| Screen | Any size and rotation, 16, 24 or 32 bits. Music needs 380×410 |
| Languages | English, Spanish and Korean |
| Sending PC | Claude: Windows and Linux. Everything else: Windows only |

Used on a Huawei MediaPad T3 8. Version 0.2 was tested in virtual machines with Debian 13
and Alpine 3.22; the 0.3 packages, only installing and removing them in containers. Sending
from Linux is untested. Android does not work: the device must run Linux, for example
[postmarketOS](https://postmarketos.org).

## Install on the device

With the package from `dist/` (see "Build"):

```
sudo apt install ./dock-tiles_0.3.0_arm64.deb && sudo sh /opt/dock/configure.sh USER   # Debian, Ubuntu, Raspberry Pi OS
tar xzf dock-0.3.0.tar.gz && sudo sh dock-0.3.0/install-local.sh USER                  # any other
```

`USER` is the one the PC will log in as over SSH; it is added to the `dock` group. If a
desktop is running, the dock is installed but not started.

Size, rotation and the place of each tile are detected automatically. Change them in
`/etc/dock.conf`. To remove it: `sudo apt remove dock-tiles`, or `install-local.sh --remove`.

| | |
|---|---|
| `dock` | view it in the terminal (for example `ssh -t user@ip dock`); `q` quits |
| `dock info` | which screen is detected and where each tile goes |
| `dock simulate 1920x1080 output.png` | image of how it would look on another screen |

A terminal with sixel (Windows Terminal 1.22 or later) shows an **exact copy** of the screen
if the window is big enough: 128×42 for 1280×800. Otherwise you get a version made of
colored blocks.

### Language

Set `language = en`, `es` or `ko` in `/etc/dock.conf` and restart the `dock` service. With
`auto` it uses the system language, or English. Weather, song titles and names arrive in
the language of the PC; the weather is translated if it differs from the one of the dock.
To add a language, see `src/lang.rs`.

## Send data from the PC

You need key-based SSH access, without a password.

1. Copy `dock/tablet.example.txt` to `dock/tablet.txt` and write `user@ip`.
2. Claude: add `dock/hooks.example.json` to `~/.claude/settings.json`, with your path.
3. Everything else (Windows): `powershell -ExecutionPolicy Bypass -WindowStyle Hidden -File dock\sender.ps1`.
   For the weather, the widgets button must be visible on the taskbar. For messages, the app
   must show notifications in Windows. `-Messages whatsapp` limits the apps (`''` turns them
   off) and `-NoNames` does not send who they are from.

Data travels over SSH. From Claude only a session code, the kind of activity and the time are
sent: never messages, commands or files. From music, the title, artist, progress and cover of
**any** audio in the browser are sent, not just YouTube. From messages, the app, how many
there are, and the name and time of the last one: never the text.

## Build

```
sh build.sh             # one executable per processor, in bin/
sh package.sh           # .tar.gz and .deb, in dist/
cargo test
bash dock/install.sh    # from the PC: installs on the device of tablet.txt, logging in as root
```

Fonts: Terminus Font for Latin and GNU Unifont for Korean, both under the SIL Open Font
License (`fonts/OFL.txt`). `fonts/hangul.py` generates the Korean one.
