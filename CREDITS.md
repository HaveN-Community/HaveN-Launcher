# Credits

- [Blockintosh](https://github.com/multision/BedrockOnMacOS) (AGPL-3.0-only) runs the game, the sign-in and the friends list. HaveN Launcher is not made or approved by its team. Its engine is a copy of theirs with small changes, made on the player's Mac; nothing of it is included here. All changes and their source: `src-tauri/src/own.rs`.
- Blockintosh itself builds on Wine, FEX, Xodus and Apple's Game Porting Toolkit. Their licenses come with it.
- Two faults of [Wine](https://www.winehq.org) (LGPL-2.1 or later) are mended in that copy. The one with the timers was corrected in Wine itself by [this change](https://github.com/wine-mirror/wine/commit/7a89cb87c77d); the way here is our own. The one with the memory comes from [bedrock-on-macos](https://github.com/Roritharr/bedrock-on-macos) (LGPL-2.1 or later). Both as source code: [docs/wine](docs/wine/README.md).
- [Cinnabar](https://github.com/cinnabar-mc/cinnabar) (PolyForm Noncommercial 1.0.0), the other way to play, with its owner's permission. Its official release is downloaded, nothing of it is included here.
- How Microsoft's Realms service is asked was learned from [gophertunnel](https://github.com/Sandertv/gophertunnel) and [prismarine-realms](https://github.com/PrismarineJS/prismarine-realms) (both MIT). No code of theirs is in here.
- The ideas for the look before playing and the cleaned report come from [BedrockOnLinux](https://github.com/Wyze3306/BedrockOnLinux) (MIT) and [Prism Launcher](https://github.com/PrismLauncher/PrismLauncher) (GPL-3.0). No code of theirs is in here.
- How arms of a skin are told apart (thin or wide) is the rule of [skinview-utils](https://github.com/bs-community/skinview-utils) (MIT). The idea to keep own skins in one skin pack comes from [minecraft-skin-fix](https://github.com/tam11a/minecraft-skin-fix) (MIT). No code of either is included.
- The list of Minecraft's versions is that of [GdkLinks](https://github.com/MinecraftBedrockArchiver/GdkLinks). It is read from there, and not part of the launcher.
- [Tauri](https://tauri.app) (MIT or Apache-2.0) is the app's frame. Its global-shortcut plugin has the same licenses.
- [serde and serde_json](https://serde.rs) (MIT or Apache-2.0).
- [tungstenite](https://github.com/snapview/tungstenite-rs), [base64](https://github.com/marshallpierce/rust-base64) (MIT or Apache-2.0) and [objc2](https://github.com/madsmtm/objc2) (MIT).

Minecraft is a trademark of Microsoft. No Minecraft files are included.
