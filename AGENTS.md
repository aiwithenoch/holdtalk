# Instructions for AI agents

HoldTalk is a dictation app: press a key, speak, and the text is pasted into the app in front. Rust, no server, no network.

## Before you start

1. Check the system: `uname -sm`, or `ver` on Windows.
   - **macOS 13+**: build it with the steps below.
   - **Windows or Linux**: there is no ready version. Tell the user that, then follow [docs/PORTING.md](docs/PORTING.md).
2. Check for 1 GB of free space.
3. Check for `cargo` 1.88+ and, on a Mac, `xcode-select -p`. If one is missing, tell the user what it is and ask before installing it.

## Build, test and install (Mac)

```bash
./build.sh                # fetches TinyASR into vendor/, then builds and signs HoldTalk.app
cargo test --release      # needs vendor/, so run build.sh first
```

Check speech without a microphone (the file must be 16 kHz, mono, 32-bit float WAV):

```bash
say -o /tmp/ht.aiff "Hello, can we meet tomorrow?"
afconvert -f WAVE -d LEF32@16000 -c 1 /tmp/ht.aiff /tmp/ht.wav
HoldTalk.app/Contents/MacOS/HoldTalk --transcribe /tmp/ht.wav
```

If HoldTalk is already installed, quit it and keep a copy of the old app first. Then:

```bash
ditto HoldTalk.app /Applications/HoldTalk.app
open /Applications/HoldTalk.app
```

**Only the user can allow permissions.** Ask them to allow Microphone, then turn HoldTalk on in System Settings > Privacy & Security > Accessibility. Never try to get around this.

Then ask the user to click into a text box, tap Fn, say a sentence and tap Fn again. A key press sent by a script does not prove that the real key works.

## If something goes wrong

- **The key does nothing after a rebuild, though Accessibility looks on.** Without a signing certificate the app is signed "ad hoc", and macOS treats every build as a new app. Run `tccutil reset Accessibility local.holdtalk.app`, open HoldTalk and allow it again. With an Apple Development certificate in the keychain, `build.sh` uses it and the permission lasts.
- **Fn opens the emoji window.** HoldTalk must be running with Accessibility allowed, because `fnkey.rs` hides the key from other apps. The user can also set System Settings > Keyboard > "Press 🌐 key to" to "Do Nothing".
- **No text appears.** Check the message in HoldTalk's menu bar menu and the microphone permission.

## Where things are

| File | Job | Mac only |
|---|---|---|
| `src/main.rs` | App start, menus, permissions, threads, messages from the page | yes |
| `src/press.rs` | Hold to talk, or tap to start and tap to finish | no |
| `src/speech.rs` | TinyASR: 16 kHz mono samples in, text out | no |
| `src/text.rs` | Filler words, style, dictionary, snippets | no |
| `src/smart.rs` | Repeated words, "scratch that", new lines and spoken lists | no |
| `src/store.rs` | Settings, totals and history in one JSON file | the path, the date call and file permissions |
| `src/ui.html` | All pages, in one file with no internet access | the `send` line and a few labels |
| `src/mic.rs` | Recording with AudioQueue | yes |
| `src/fnkey.rs` | Catches Fn (key 63) and the emoji key (179) macOS sends after it | yes |
| `src/paste.rs` | Pastes with Cmd+V, then puts the clipboard back | yes |
| `src/pill.rs` | The small black bar shown while listening | yes |
| `src/window.rs` | The window, a WKWebView showing `ui.html` | yes |

The flow is: key → `press.rs` → `record_loop` → `speech_loop` → `finished` → `text::polish` → paste and save.

## Changing it

People are meant to make this project their own. When they ask for a change, make it, even if it moves away from how HoldTalk works today. The `demo/` folder builds the website: a landing page, and an online demo made from `src/ui.html` with made-up data. Run `node demo/build.mjs` after changing the page to check that it still builds.

- **Another language:** choose a pack from [TinyASR's models](https://github.com/dkaraush/tinyasr/tree/main/models), delete `vendor/`, and run `PACK=<name without .tzf.gz> ./build.sh`. Update `LANGUAGES` and the default `language` in the Rust code, and the language list in `ui.html`. Filler words and smart cleanup only work in English.
- **Another key:** add it to `SHORTCUTS` in `main.rs` and to the list in `ui.html`.
- Keep it offline. Do not add network requests, analytics or accounts unless the user asks.
- Users have real data in `holdtalk.json`. New fields need a default so older files still load.
