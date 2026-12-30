# HoldTalk

Talk instead of typing, in any app. Tap a key, speak, tap it again, and your words are typed where your cursor is.

The speech model runs on your own computer, so there is no subscription, no account and no internet needed once it is built. It is a personal, open-source take on apps like Wispr Flow, written in Rust and powered by [TinyASR](https://github.com/dkaraush/tinyasr).

🖱️ **[Try the live demo](https://holdtalk.vercel.app/demo)** · [Website](https://holdtalk.vercel.app)

[![Watch the video: Built My Own Wispr Flow with Tiny ASR](https://i.ytimg.com/vi/ra0m_uv_51w/maxresdefault.jpg)](https://youtu.be/ra0m_uv_51w)

▶️ **[Watch the video: Built My Own Wispr Flow with Tiny ASR](https://youtu.be/ra0m_uv_51w)**

## What it does

- **Dictate anywhere:** tap to start and tap to finish, or hold the key while you talk.
- **Home and Insights:** total words, speaking speed, streak, this month against last month, and the apps you talk in most.
- **Dictionary:** teach it names and words it gets wrong.
- **Smart cleanup:** drops repeated words, and understands "scratch that", "new line", "new paragraph" and spoken lists ("number one… number two…", "first… second…", "bullet point…"). English only, with plain rules and no extra AI.
- **Snippets:** say "my link" and it types your whole link.
- **Style:** formal, casual or very casual punctuation and capitals, for each kind of app.
- **Scratchpad:** a place to talk your ideas out.
- **Languages:** English, Spanish, Italian and Portuguese. TinyASR has packs for many more (see [AGENTS.md](AGENTS.md)).

## Make it your own

HoldTalk is a project to build on, not a finished product. It was made for one person's way of working, so take it and change whatever you want: the key, the look, the language, the features, even the name. You don't need to know how to code. Tell your AI agent what you want, for example:

> Change the shortcut to Right Option.

> Make the window dark, with blue instead of green.

> Switch it to French. Follow the language steps in AGENTS.md.

> Add a page that shows how many minutes I talked each day.

> When I say "smiley face", type an emoji instead of the words.

Ask for one change at a time, try it, then ask for the next.

## Get it on your computer

| | Status | Start here |
|---|---|---|
| **Mac** | Ready to build | [Mac](#mac) |
| **Windows** | No ready version yet. Your AI agent can write it from the guide. | [Windows](#windows) |
| **Linux** | No ready version yet. Your AI agent can write it from the guide. | [Linux](#linux) |

The speech model, text clean-up, key logic and pages are shared. The microphone, keyboard, paste and window parts are different on each system, and so far only the Mac ones are written.

For the AI route, open Claude Code, Codex, Cursor or a similar agent in an empty folder and paste the prompt for your system.

### Mac

> Clone https://github.com/aiwithenoch/holdtalk and read AGENTS.md. Check my computer, then build HoldTalk, test it and install it for me. Tell me when I need to allow a permission myself.

Or build it yourself. You need macOS 13 or newer, about 1 GB of free space, Apple's command line tools (`xcode-select --install`) and [Rust](https://rustup.rs) 1.88 or newer. The first build downloads TinyASR and one language pack, about 35 MB.

```bash
git clone https://github.com/aiwithenoch/holdtalk
cd holdtalk
./build.sh
cp -R HoldTalk.app /Applications/
open /Applications/HoldTalk.app
```

Allow **Microphone**, to hear you, and **Accessibility**, to notice the key and type into other apps. The key is **Fn**; you can change it in Settings.

It was built and used on an M1. Intel Macs should work but have not been tested.

### Windows

> Clone https://github.com/aiwithenoch/holdtalk and read AGENTS.md and docs/PORTING.md. I'm on Windows. Check my computer, then write the Windows version step by step, using Right Ctrl as the key. Start by getting speech to text working on an audio file, then the microphone, the key and pasting, then the window. Test each step and ask me to try it with my real voice.

You need [Rust](https://rustup.rs) and Microsoft's C++ Build Tools, which the Rust installer offers to set up. Expect some back and forth: the guide has not been tried on a Windows PC yet.

### Linux

> Clone https://github.com/aiwithenoch/holdtalk and read AGENTS.md and docs/PORTING.md. I'm on Linux. Check my computer and whether I use X11 or Wayland, then write the Linux version step by step. Start by getting speech to text working on an audio file, then the microphone, the key and pasting, then the window. Test each step and ask me to try it with my real voice.

You need [Rust](https://rustup.rs) and a C compiler. X11 is easier than Wayland, which limits what apps can do with keys and pasting. This has not been tried yet either.

**Got it working on Windows or Linux?** Open a pull request, so the next person can just build it.

## Privacy

HoldTalk has no server and makes no network requests. Audio is kept in memory only while it is being turned into text. Your last 1,000 dictations, your totals and your settings are stored in one file on your computer. On a Mac it is `~/Library/Application Support/HoldTalk/holdtalk.json`. You can delete dictations from Home, or clear them all in Settings.

## How it was made

The whole app was built by talking to Claude. [docs/PROCESS.md](docs/PROCESS.md) has the steps, the prompts and the problems we hit.

## License

HoldTalk is [MIT](LICENSE). TinyASR and its speech models are Apache 2.0, and the voice detector is [Silero VAD](https://github.com/snakers4/silero-vad) (MIT). `build.sh` downloads them; they are not copied into this repository.

HoldTalk is not connected to Wispr Flow, Telegram or the TinyASR authors.
