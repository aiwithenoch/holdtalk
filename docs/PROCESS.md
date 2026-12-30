# How HoldTalk was made

HoldTalk was built in one day by describing it to Claude, trying it, and saying what was wrong. The first working version, "hold a key, talk, and it types", took about five minutes. The pages, permissions and fixes came after that.

## The steps

1. **Pick the model.** We asked what TinyASR could do and whether it would run well on the Mac in front of us.
2. **Build the smallest useful thing.** One key, one microphone, one paste. No window.
3. **Add the app around it.** A window, then Home, Insights, Dictionary, Snippets, Style, Scratchpad and Settings.
4. **Use it for real and report what breaks.** This is where most of the work was.

## Prompts you can reuse

These are tidied-up versions of what we asked, in order.

**Start**

> Read https://github.com/dkaraush/tinyasr and check my computer's specs. I want my own Wispr Flow: I hold a key, talk, let go, and the text is typed into whatever app I'm in. Use Rust, run the speech model on my computer, and never use the internet. Build the smallest version that works.

**Add the pages**

> Add a window with a sidebar: Home, Insights, Dictionary, Snippets, Style, Scratchpad and Settings. Home shows my total words, speaking speed, streak, this month against last month, and my past dictations. Everything stays on my computer.

**Change the key**

> Switch the shortcut to Fn. I tap once to start and tap again to finish, and it has to work in every app.

**Fix what you see**

> When I tap Fn, the Mac's emoji window opens too and my words go into its search box. Find what opens it and stop it, then compare the old and new versions to show it worked.

## What went wrong, and the fix

| Problem | Cause | Fix |
|---|---|---|
| The Mac kept forgetting HoldTalk's permission | Every unsigned rebuild looks like a new app | Sign with a certificate, and install in Applications |
| Quick taps did nothing | It only supported holding the key | `press.rs`: a tap shorter than 0.35 s starts hands-free talking |
| The black bar seemed missing | It opened on the other screen | It now opens on the screen the mouse is on |
| Fn also opened the emoji window | macOS sends a second key, 179, after a tap on Fn | `fnkey.rs` catches both keys before other apps see them |

## What we learned

- Say what you see on the screen, not what you think the bug is. A screenshot helped most.
- Test with your real key and your real voice. Scripted key presses worked even while the real one was broken.
- Ask for one change at a time, and keep the last working version.
