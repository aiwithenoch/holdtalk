# HoldTalk

Talk instead of typing, in any app on your Mac. Tap **Fn**, speak, tap **Fn** again, and your words are typed where your cursor is.

The speech model runs on your own computer, so there is no subscription, no account and no internet needed once it is built. It is a personal, open-source take on apps like Wispr Flow, written in Rust and powered by [TinyASR](https://github.com/dkaraush/tinyasr).

▶️ **[Watch the video: Built My Own Wispr Flow with Tiny ASR](https://youtu.be/ra0m_uv_51w)**

## What it does

- **Dictate anywhere:** tap to start and tap to finish, or hold the key while you talk.
- **Home and Insights:** total words, speaking speed, streak, this month against last month, and the apps you talk in most.
- **Dictionary:** teach it names and words it gets wrong.
- **Snippets:** say "my link" and it types your whole link.
- **Style:** formal, casual or very casual punctuation and capitals, for each kind of app.
- **Scratchpad:** a place to talk your ideas out.
- **Languages:** English, Spanish, Italian and Portuguese. TinyASR has packs for many more (see [AGENTS.md](AGENTS.md)).

## Build it with an AI agent

Open Claude Code, Codex, Cursor or a similar agent in an empty folder and paste this:

> Clone https://github.com/aiwithenoch/holdtalk and read AGENTS.md. Check my computer, then build HoldTalk, test it and install it for me. If I'm not on a Mac, follow docs/PORTING.md to make a version for my system. Tell me when I need to allow a permission myself.

## Build it yourself (Mac)

You need macOS 13 or newer, about 1 GB of free space, Apple's command line tools (`xcode-select --install`) and [Rust](https://rustup.rs) 1.88 or newer.

```bash
git clone https://github.com/aiwithenoch/holdtalk
cd holdtalk
./build.sh
cp -R HoldTalk.app /Applications/
open /Applications/HoldTalk.app
```

The first build downloads TinyASR and one language pack, about 35 MB.

Then allow two things when HoldTalk asks: **Microphone**, to hear you, and **Accessibility**, to notice the key and type into other apps.

## Does it work on my computer?

| System | Status |
|---|---|
| Mac with Apple Silicon | Works. Built and used on an M1. |
| Mac with Intel | Should build, not tested. |
| Windows | Not built yet. [docs/PORTING.md](docs/PORTING.md) tells you, or your AI agent, what to write. |
| Linux | Not built yet. Same guide. |

## Privacy

HoldTalk has no server and makes no network requests. Audio is kept in memory only while it is being turned into text. Your last 1,000 dictations, your totals and your settings are stored in one file on your Mac: `~/Library/Application Support/HoldTalk/holdtalk.json`. You can delete dictations from Home, or clear them all in Settings.

## How it was made

The whole app was built by talking to Claude. [docs/PROCESS.md](docs/PROCESS.md) has the steps, the prompts and the problems we hit.

## License

HoldTalk is [MIT](LICENSE). TinyASR and its speech models are Apache 2.0, and the voice detector is [Silero VAD](https://github.com/snakers4/silero-vad) (MIT). `build.sh` downloads them; they are not copied into this repository.

HoldTalk is not connected to Wispr Flow, Telegram or the TinyASR authors.
