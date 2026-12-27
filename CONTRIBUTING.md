# Contributing to Jogakbo

Thank you for wanting to help! You can write in English or in Spanish, and small changes are as welcome
as big ones. For a big one, open an [issue](https://github.com/OscarMinjarez/jogakbo/issues) first, so that
nobody works for nothing.

## Without knowing Rust

| | |
|---|---|
| **A theme** | A text file of about ten lines. Press `t` and choose **New theme**, or see [Themes](README.md#themes) |
| **A plugin** | Also a text file, with any command: see [Plugins](README.md#plugins) and the two in [`scripts/plugins`](scripts/plugins) |
| **Try it** | On macOS, on Windows, in other terminals and on old tablets. Say what worked and what did not |
| **Words** | The texts of the program are in [`src/lang/texts.rs`](src/lang/texts.rs), one line for each: English, Spanish and Korean |

What you make goes in the folders `themes` and `plugins`, next to your `jogakbo.conf`:
`~/.local/state/jogakbo` on Linux and `%LOCALAPPDATA%\jogakbo` on Windows. The dock notices the changes while you
write, so there is nothing to compile.

To share a theme, add it to [`themes`](themes), put its line in `src/graphics/theme.rs` and its title in
`src/lang/texts.rs`. To share a plugin, add it to `scripts/plugins`, with a comment at the top that says what it
needs and whether it sends anything to the Internet.

## When something fails

Open an issue with:

- the system, the terminal and its size, and what `jogakbo version` says;
- what you did, what you expected and what happened;
- a picture, if it is something that is seen. **Hide names, messages and songs that are yours.**

## With Rust

You need Rust 1.89 or later. On Linux, without anything else:

```
git clone https://github.com/OscarMinjarez/jogakbo
cd jogakbo
cargo run --release      # the dock, in a terminal with sixel; q quits
cargo test
```

To see a change without a terminal, draw the dock into an image:

```
cargo run --release -- simulate 1280x800 dock.png theme=nord language=en
```

### Where things are

| | |
|---|---|
| `src/dock` | Puts the tiles together; touches, menus and sizes |
| `src/tiles` | One module for each tile. Those that people make are in `custom` |
| `src/graphics` | Images, letters, icons and themes |
| `src/computer` | Reads the music, volume, messages and so on of the PC, for each system |
| `src/terminal`, `src/device` | Where it is drawn: a terminal, or the whole screen of a device |
| `src/receive` | Checks what arrives from the PC before it is used |

A new kind of tile is a type with the trait `Source` in `src/tiles/custom/sources`, and a new action, one with the
trait `Action` in `src/tiles/custom/actions`. Each one declares its options and goes in the list of its `mod.rs`: the
menus and the files come from there. `disk.rs` and `theme.rs` are short ones to start from.

### Before sending it

```
cargo fmt
cargo clippy --all-targets
cargo test
```

- Every text that is seen goes through `tr` or `fill` and is in the three languages; a test looks for those that are
  missing. If you do not know one of them, say so in the pull request and we will do it together.
- Jogakbo is small and light on purpose: think twice before adding a dependency.
- Nothing is sent to the Internet unless the person turns it on, and the README says so.
- Use made-up names and songs in tests and pictures.

GitHub runs the tests on Linux, Windows and macOS for each pull request.

By contributing, you agree that your work is published under the [MIT license](LICENSE) of the project.
