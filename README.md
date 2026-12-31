# HaveN Launcher

A Mac launcher for **HaveN Clash**, built with Rust and Tauri 2.

**NOT AN OFFICIAL MINECRAFT PRODUCT. NOT APPROVED BY OR ASSOCIATED WITH MOJANG OR MICROSOFT.**

Made by the HaveN Clash team. Contact: [write to us here](https://github.com/HaveN-Community/HaveN-Launcher/issues). Everybody can read what is written there, so leave out passwords, codes and private things.

## Download and test

This is an early test version. Things can go wrong.

1. Open [Releases](https://github.com/HaveN-Community/HaveN-Launcher/releases) and download the newest `HaveN-Launcher` zip
2. Open the zip and drag HaveN Launcher into your Applications folder
3. Open it. Your Mac stops it the first time, because the app is not checked by Apple yet
4. Open System Settings, then Privacy & Security, scroll down and press Open Anyway. You only do this once
5. Sign in with the Microsoft account that owns Minecraft for Windows

You need macOS 15 or newer, a Mac with Apple silicon, and about 10 GB of free space. Something wrong? [Tell us here](https://github.com/HaveN-Community/HaveN-Launcher/issues).

## What it does

- **Play:** starts your own copy of Minecraft for Windows on your Mac
- **Sign in with Xbox:** on Microsoft's own page. The launcher never sees your password
- **Friends:** your Xbox friends, and who is playing
- **Season 1, the book, how to play, the realm:** the game's story and guide, in the look of its own menus
- **Settings:** low, medium or high, the best choice for your Mac, a light setup for vibrant visuals, and each setting by itself, Minecraft's own ones too. Those are changed only while the game is closed; the file from before stays beside it as `options.before-haven-launcher.txt`
- **The realm:** HaveN Clash first, in a big card; below it the player's other realms, invites and codes, and how to get a realm. An owner gets a dashboard: live player count, who is there, open or closed, what new players may do, an invite link
- **Packs (for owners and makers):** which version of a pack is on this Mac and which in the realm, and a new version with one click. The last step, putting it into the realm, is only possible in Minecraft itself
- **Messages (for owners and makers):** tell the players on Discord what is new, through a channel's webhook or the HaveN bot, which can also send it as DMs to people who asked for them. The link is kept in the Mac's keychain, and nothing is sent without a press on Send
- **Its own engine:** a copy of the part of Blockintosh that runs Minecraft, with three small changes (see `src-tauri/src/own.rs`). It is made on the player's Mac, from the Blockintosh that is there or from its official release. Worlds, packs and the sign-in stay where they are. If a start with it fails, the next one is with Blockintosh's
- **Minecraft comes by itself:** a new player only signs in. The launcher then gets the newest Minecraft from the Microsoft Store with that sign-in, and later each new version. The version before stays on the Mac; older ones the launcher got itself are removed. "Not now" stops a download, and a switch in the settings turns it off
- **A look before you play:** says so when low power mode, a full memory, a full disk or an empty battery will make the game slow
- **Problem report:** a file about the last start in Downloads, without names, accounts, addresses or codes. It is sent nowhere
- **Room for other apps:** while you are in another app, Minecraft gets the Mac's full speed only half of the time
- **Rosetta or FEX:** the two ways Blockintosh can run the game, as a switch in the settings. The launcher keeps its own choice and does not change that of Blockintosh's window. **Apple or Mullion:** the two ways the picture is drawn
- **Debug display:** a small window over the game, in full screen too, with fps, a graph of every second, memory, heat, and what slows the game down. Pick what it shows, how big and how see-through it is. Drag it anywhere; Control + Option + D or the H in the menu bar turns it on and off, also in the game
- **Developer mode:** com.mojang and your packs with one click, import, export, and reload in the game. For the reload, the world needs cheats, and you type `/connect localhost:19135` once in its chat. The launcher listens only on this Mac

The part that runs the game comes from [Blockintosh](https://blockintosh.org). You don't have to install Blockintosh: without it, the launcher gets its official release (914 MB) and checks it first. You need macOS 15 or newer, a Mac with Apple silicon, and a Microsoft account that owns Minecraft for Windows. The launcher contains no Minecraft files.

## Build it

You need Rust and the Tauri command line tool.

```bash
cargo install tauri-cli --version "^2" --locked
```

```bash
cd src-tauri && cargo test && cargo tauri build
```

To look at the screens without building, serve the `ui` folder and open it in a browser. It then shows a made-up player.

```bash
python3 -m http.server 8461 --directory ui
```

## Where things are

| Folder | What is in it |
|---|---|
| `ui/content/*.json` | every text: chapters, the book, how to play, the realm's code, tips, colors |
| `ui/art/` | pictures and the letters |
| `ui/app.js`, `ui/looks.js`, `ui/style.css` | the pages, the gradients, the look |
| `src-tauri/src/engine.rs` | everything asked of Blockintosh |
| `src-tauri/src/own.rs` | the launcher's own engine, and every change in it |
| `src-tauri/src/realms.py` | everything asked of Microsoft's Realms service |
| `src-tauri/src/cinnabar.rs` | Cinnabar, switched off for now (`CINNABAR` in `ui/app.js`) |
| `src-tauri/src/ready.rs`, `report.rs` | the look before playing, the problem report |
| `src-tauri/src/mac.rs` | which settings suit which Mac |
| `src-tauri/src/inside.rs` | Minecraft's own settings (options.txt) |
| `src-tauri/src/calm.rs` | room for other apps |
| `src-tauri/src/meter.rs`, `ui/meter.*` | the debug display |
| `src-tauri/src/dev.rs`, `link.rs` | Developer mode: packs, and the line to the game |
| `src-tauri/src/raise.rs` | a new version of the packs, everywhere the old number stands |
| `src-tauri/src/news.rs` | messages to the players on Discord |

To try the debug display and the new pages for a few seconds, with what they show written in the terminal: `cd src-tauri && HAVEN_TRY=1 cargo run`

**When the realm opens:** put its code into `ui/content/realm.json` (`"code"`), and its number (`"id"`), so that the launcher knows which of a player's realms it is.
**When a chapter opens:** put its text into `season.json` and `book.json`.

## License

The code is AGPL-3.0-only, see [LICENSE](LICENSE). Credits: [CREDITS.md](CREDITS.md).
The HaveN Clash name, logo, pictures, letters and story belong to the HaveN Clash team and are not covered by the code's license.
