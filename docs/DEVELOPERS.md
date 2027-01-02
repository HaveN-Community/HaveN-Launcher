# For developers

How the launcher works inside. Just want to play? Go back to the [front page](../README.md).

## Everything it does

- **Play:** starts your own copy of Minecraft for Windows on your Mac
- **Sign in with Xbox:** on Microsoft's own page. The launcher never sees your password
- **Friends:** your Xbox friends, and who is playing
- **Season 1, the book, how to play, the realm:** the game's story and guide, in the look of its own menus
- **Settings:** low, medium or high, the best choice for your Mac, a light setup for vibrant visuals, and each setting by itself, Minecraft's own ones too. Those are changed only while the game is closed; the file from before stays beside it as `options.before-haven-launcher.txt`
- **Benchmark:** Control + Option + B in a world counts for a minute (or half a one, or two) what the game's own engine tells each second: frames, the slow seconds, the longest stop, how late mouse and keys arrive, memory and heat. The last twelve stay on this Mac with the settings they ran with, so two of them can be compared
- **Shader packs:** resource packs made for vibrant visuals (`"pbr"` in their manifest), dropped on the window. The launcher weighs one before it is on: the pictures' width x height x 4 bytes, as in Microsoft's texture budgets, against the memory of the Mac. Files that name a picture the pack does not have are found too, and can be mended: they get another name, so that Minecraft's own pictures show. After a game the row says how it really ran (`ran.rs`). A heavy one asks first and gets a smaller picture, one that is far too strong gives a warning. They are switched on in the game's own `global_resource_packs.json`. Packs with compiled `*.material.bin` need a changed game: they are refused, and nothing of Minecraft is ever changed
- **Dressing room:** the skins that can be read on this Mac (the player's imports, skin packs, Minecraft's nine) on a figure that can be turned, own ones from a PNG, and capes from any picture. Own ones go into a skin pack of their own, "HaveN wardrobe", and the worn one into Minecraft's settings; the one from before can be put back. Bought skins are locked and stay locked
- **The realm:** HaveN Clash first, in a big card; below it the player's other realms, invites and codes, and how to get a realm. An owner gets a dashboard: live player count, who is there, open or closed, what new players may do, an invite link
- **Packs (for owners and makers):** which version of a pack is on this Mac and which in the realm, and a new version with one click. The last step, putting it into the realm, is only possible in Minecraft itself
- **Messages (for owners and makers):** tell the players on Discord what is new, through a channel's webhook or the HaveN bot, which can also send it as DMs to people who asked for them. The link is kept in the Mac's keychain, and nothing is sent without a press on Send
- **Its own engine:** a copy of the part of Blockintosh that runs Minecraft, with a few small changes (see `src-tauri/src/own.rs`) and two faults of Wine mended (`src-tauri/src/cures.rs`, [docs/wine](wine/README.md)). It is made on the player's Mac, from the Blockintosh that is there or from its official release. Worlds, packs and the sign-in stay where they are. If a start with it fails, the next one is with Blockintosh's
- **Minecraft comes by itself:** a new player only signs in. The launcher then gets the newest Minecraft from the Microsoft Store with that sign-in, and later each new version. The version before stays on the Mac; older ones the launcher got itself are removed. "Not now" stops a download, and a switch in the settings turns it off
- **Copies of worlds:** after each game every world that was played is copied (a copy costs almost no room, because both share their blocks on the disk). A copy comes back as a new world, so nothing is written over; copies of a world that is gone stay. A world can also be saved as a file
- **Pictures:** everything taken in the game with F2, to look at, copy or throw into the Mac's trash
- **It renews itself:** at most every 20 hours the launcher reads `latest.json` of the newest release on GitHub. Nothing about the player goes with it. The new version is checked (size, checksum, signature, version), and changes place with the old one in one step when the player presses it. The one from before is kept and comes back by itself if the new one does not open
- **Repair, safe settings, room on the disk:** looks at every file of Minecraft and gets the same version again if some are broken; settings that run anywhere, for a game that closes by itself; old versions and left-over files, with their size
- **Check-up:** looks at nine things one after the other (the Mac, the engine, Minecraft's files, the sign-in, the internet, Minecraft's settings, the worlds, the shader pack, the last games) and offers one button for what it can repair. It changes nothing by itself
- **Your own servers:** a list the player writes. Each is asked how many play there, in the old way (UDP) and the new one (`/v1/join`) at once. Play goes in with Minecraft's own connect link, and the server is written into the game's own list too, should the link lead nowhere
- **All versions of Minecraft,** behind the number under Play: the previews that come next and every version there was, asked anew every two minutes while the page is open. Only to look at: the page never gets an address of a package, and old ones are locked, since realms need the newest. Numbers come from [GdkLinks](https://github.com/MinecraftBedrockArchiver/GdkLinks), names and days from the notes Mojang writes for its own launcher
- **Worlds of another account** on the same Mac are shown with the copies of worlds, and a copy of one can be brought over. Worlds and packs that are double-clicked in Finder go into Minecraft; while it runs, they wait
- **It keeps itself whole:** its small files are written whole or not at all, each with the one from before beside it; programs that are asked something have a deadline; a page that breaks says so and the others go on; after two openings that ended too soon the third one is quiet, without the chat
- **It fits the window:** everything is drawn bigger or smaller with the window, and by hand under settings, launcher
- **A look before you play:** says so when low power mode, a full memory, a full disk or an empty battery will make the game slow
- **Problem report:** a file about the last start in Downloads, without names, accounts, addresses or codes. It is sent nowhere
- **Room for other apps:** while you are in another app, Minecraft gets the Mac's full speed only half of the time
- **Rosetta:** the game always runs with it, whatever Blockintosh's window has chosen. That choice stays as it is. **Apple or Mullion:** the two ways the picture is drawn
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
| `ui/app.js`, `ui/more.js`, `ui/looks.js`, `ui/style.css` | the pages, the smaller pages (one world, pictures, what is new, room on the disk), the gradients, the look |
| `ui/parts.js` | every setting: its name, choices, normal value and place |
| `ui/bench.js`, `src-tauri/src/bench.rs` | the benchmark: its page, and what counts |
| `ui/packs.js`, `src-tauri/src/shaders.rs` | shader packs: their rows and the warning, what they are and how heavy |
| `ui/wear.js`, `src-tauri/src/wardrobe.rs` | the dressing room: the figure (WebGL) and the page, the skin pack and the worn skin |
| `src-tauri/src/engine.rs` | everything asked of Blockintosh |
| `src-tauri/src/own.rs` | the launcher's own engine, and every change in it |
| `src-tauri/src/menus.rs`, `src-tauri/menus/` | HaveN menus: Minecraft's newer menus are web pages that no resource pack can change. This makes recoloured copies of the player's own files and lays them beside the game's for one start. The game's folder is never touched, and nothing of Mojang's is in this launcher. `frame.js` puts the launcher's own side and window round those pages. `world.js` goes the same way, also without the pack: Minecraft 26.71 takes no link to a world any more, so "jump back in" opens the game at its Play page and presses the world there, once. Where Minecraft has a question about that world, the player gets the page. `docs/make/menus.cjs` and `docs/make/world.cjs` play both scripts through |
| `src-tauri/src/window.rs`, `src-tauri/native/` | the guard for the game's window: it mends the size after full screen, and while the window is dragged it holds the steps back, so the game is told once. It also mutes the game while another app is in front (`HAVEN_HUSH`) |
| `src-tauri/src/cures.rs`, `docs/wine/` | the two faults of Wine: the changed bytes, and the same as source code with its authors |
| `src-tauri/src/realms.py` | everything asked of Microsoft's Realms service. `wake` opens a sleeping realm before the game starts: started with a link, the game asks only once |
| `src-tauri/src/worlds.rs`, `copies.rs` | the player's own worlds, to jump back in, and their copies |
| `src-tauri/src/photos.rs`, `disk.rs` | the pictures from the game, the room on the disk |
| `src-tauri/src/update.rs`, `update.sh` | how the launcher renews itself. `bash docs/make/latest.sh <zip>` writes the file it reads |
| `src-tauri/src/safe.rs`, `ui/safe.js` | what keeps the launcher whole: files, locks, deadlines, the quiet opening, pages that break |
| `src-tauri/src/checkup.rs`, `ui/check.js` | the check-up, files opened from Finder, and how long one played (`games.rs`) |
| `src-tauri/src/servers.rs`, `ui/servers.js` | the player's own servers |
| `src-tauri/src/versions.rs`, `ui/versions.js` | all versions of Minecraft and the coming previews |
| `src-tauri/src/cover.rs`, `curtain.rs`, `ui/cover.*` | our loading screen over the game, and when it comes and goes |
| `src-tauri/src/cinnabar.rs` | Cinnabar, switched off for now (`CINNABAR` in `ui/app.js`) |
| `src-tauri/src/ready.rs`, `report.rs` | the look before playing, the problem report |
| `src-tauri/src/mac.rs` | which settings suit which Mac |
| `src-tauri/src/fit.rs`, `points.rs` | the window: its place, its size, and how big everything in it is drawn |
| `src-tauri/src/inside.rs` | Minecraft's own settings (options.txt) |
| `src-tauri/src/calm.rs` | room for other apps |
| `src-tauri/src/display/` | the debug display: its choices (`mod.rs`), its drawing (`face.rs`, `paint.rs`) and its window (`panel.rs`) |
| `src-tauri/src/meter.rs`, `sensors.rs` | its numbers: from the game's log, and from macOS, without starting other programs |
| `src-tauri/src/activity.rs` | what Discord shows (`discord-application.txt`: the public number of the application there) |
| `src-tauri/src/ran.rs` | how each game ran, and the next try for vibrant visuals |
| `src-tauri/src/starts.rs` | how long the last ten starts took, step by step (`starts.json`) |
| `src-tauri/src/stays.rs` | the HaveN Resource Pack goes back on when Minecraft switched it off because it was closed while loading (`stays.json`) |
| `src-tauri/src/packs.rs`, `ui/mypacks.js` | the page of the packs: what there is, on and off, in and out |
| `src-tauri/src/vanilla.rs` | our own HaveN Resource Pack on it: got from its page on GitHub by its checksum, switched, renewed |
| `src-tauri/src/java.rs`, `java_names.txt`, `docs/make/java_names.py` | a pack of Minecraft Java becomes one of Bedrock: a table of names, and what Bedrock builds another way |
| `src-tauri/src/java_more.rs`, `java_facts.txt`, `java_old.txt`, `docs/make/java_facts.py` | everything beyond pictures: models, random looks, sky, menus, particles, sounds, texts, 3D items, and packs from before 1.6 |
| `src-tauri/src/net.rs` | the internet check: 50 pings to the player's router and 50 to 1.1.1.1, only when it is pressed |
| `src-tauri/src/dev.rs`, `link.rs` | Developer mode: packs, and the line to the game |
| `src-tauri/src/raise.rs` | a new version of the packs, everywhere the old number stands |
| `src-tauri/src/news.rs` | messages to the players on Discord |
| `docs/make/button.py`, `.github/workflows/downloads.yml` | the download button of the front page. GitHub counts anew every hour and keeps the picture in the branch `downloads` |
| `docs/make/sounds.py`, `ui/sounds/` | the sounds of a new chat message, made by this program |
| `docs/pictures/`, `docs/make/` | the pictures of the front page, and how to take them again: `bash docs/make/make.sh` |

To try a part for a few seconds without anything on your screen, with what it does written in the terminal: `cd src-tauri && HAVEN_TRY=display cargo run` (or `cover`, or `rest` for the pages and the window that rests while the game runs). To look at the debug display's drawings: `HAVEN_FACES=/some/folder cargo test pictures -- --ignored`. Its letters come from `docs/make/letters.py`

To steer a test build without clicking: `open -n --env HAVEN_HAND=/tmp/hand.js "HaveN Launcher.app"`. What is written into that file, the page does, and its answer lies beside it in `/tmp/hand.js.said`. Only builds with `--debug` listen.

To look at every page in every state at five sizes: `python3 -m http.server 8475` in the folder of the launcher, open `http://localhost:8475/docs/make/sweep.html`, and in its console `await sweep()`. It tells script errors, cut words, buttons on top of each other, missing pictures and more, in about four minutes. Change no files while it runs. `await press()` presses every button of every page once; `await press(undefined, "fail")` and `await press(undefined, "null")` do it while every question goes wrong or gets no answer.

**When the realm opens:** put its code into `ui/content/realm.json` (`"code"`), and its number (`"id"`), so that the launcher knows which of a player's realms it is.
**When a chapter opens:** put its text into `season.json` and `book.json`.
