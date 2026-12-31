# Two changes in Wine

HaveN Launcher's own copy of the engine holds Wine 12.0-rc1 with two changes. Wine is LGPL-2.1 or later, and so are these two files.
The launcher changes the finished programs (`src-tauri/src/cures.rs`: the places and the bytes); here is the same as source code.

| File | What it cures | Where it comes from |
| --- | --- | --- |
| `timers.patch` | A timer that is not set rang all the time and kept Wine's helper program busy. | Our own way for the finished program. Wine corrected the same fault on 14 Dec 2026: [commit 7a89cb87c77d](https://github.com/wine-mirror/wine/commit/7a89cb87c77d) by Piotr Caban, [bug 60694](https://bugs.winehq.org/show_bug.cgi?id=60694) |
| `memory.patch` | Small pieces of memory were taken apart and built again all the time. | [lfh48-group-cache.patch](https://github.com/Roritharr/bedrock-on-macos/blob/main/patches/wine/lfh48-group-cache.patch) of bedrock-on-macos, LGPL-2.1 or later |

`tests/` has the three little Windows programs that were used to check them. They build on a Mac with clang and the `rust-lld` of Rust: see the first line of each.
