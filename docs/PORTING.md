# Making HoldTalk for Windows or Linux

There is no Windows or Linux version yet. This is a plan, written from the Mac code. None of it has been tried on Windows or Linux, so test each step.

## What you can keep

`press.rs`, `text.rs`, `smart.rs` and `speech.rs` have no Mac code in them. TinyASR is plain Rust and has fast paths for x86_64 and ARM. `store.rs` and `ui.html` need small changes. Their tests should still pass.

## What to write for Windows

| Mac file | What it must do | Windows way |
|---|---|---|
| `mic.rs` | Give 16 kHz, mono, `f32` samples and a loudness level. Stop collecting after 5 minutes. | `waveInOpen` with `WAVE_MAPPER`, or the `cpal` crate plus your own resampling |
| `fnkey.rs` and key code in `main.rs` | Report the key going down and up in every app, and notice other keys | `SetWindowsHookEx` with `WH_KEYBOARD_LL`. Return quickly from the hook. |
| `paste.rs` | Save the clipboard, paste, put it back unless something new was copied | Clipboard functions with `CF_UNICODETEXT`, `SendInput` for Ctrl+V, `GetClipboardSequenceNumber` |
| `pill.rs` | A small bar that never takes the focus, on the screen with the mouse | A window with `WS_EX_TOPMOST`, `WS_EX_NOACTIVATE`, `WS_EX_TOOLWINDOW`, `WS_EX_LAYERED` and `WS_EX_TRANSPARENT` |
| `window.rs` | Show `ui.html`, take its messages, run `update(...)` and `insert(...)` | WebView2, for example through the `wry` and `tao` crates |
| `main.rs` | Tray icon, threads, name of the app in front | `Shell_NotifyIcon`, `GetForegroundWindow` and the program's file name |

Things that differ:

- **Do not use Fn.** Most keyboards handle it themselves and Windows never sees it. Use Right Ctrl. Avoid Right Alt, which types accents on many keyboards.
- **`store.rs`:** save in `%APPDATA%\HoldTalk`. Replace `localtime_r` and the Unix file permissions. `kind_of_app` compares Mac app ids, so match program names such as `whatsapp.exe` and `outlook.exe`.
- **`ui.html`:** `send` uses `window.webkit.messageHandlers.app`. WebView2 uses `window.chrome.webview.postMessage`, and `wry` uses `window.ipc.postMessage`. Change the key names and "this Mac".
- **Model files:** unpack `speech.tzf` and `silero_vad.onnx` next to the program and change `models_dir`. `build.sh` shows where they come from. On Windows, write the same steps in PowerShell.
- **Apps running as administrator** ignore keys and pastes from normal programs. Tell the user; do not run HoldTalk as administrator to get around it.

## Linux

Use `cpal` for the microphone and `wry` for the window. On X11, `XGrabKey` or XInput2 can watch the key and XTest can paste. Wayland blocks both on purpose, so use the desktop's global shortcuts portal and expect differences between desktops.

## A good order

1. Put the Mac files behind `#[cfg(target_os = "macos")]` and the `objc2` crates under `[target.'cfg(target_os = "macos")'.dependencies]`. The Mac version must still build.
2. Get `--transcribe` working on a WAV file. This proves that TinyASR runs.
3. Microphone, then the key, then paste. Now it is a usable dictation tool.
4. The window and pages, then the pill and tray icon.
5. Ask the user to try the real key with their real voice in three apps: a browser, a chat app and a text editor.

Got it working? Please open a pull request.
