// Stands in for the Rust app in the online demo. All data here is made up, and nothing leaves the page.
{
  const DAY = 864e5, now = Date.now()
  const at = (daysAgo, minutesAgo = 0) => now - daysAgo * DAY - minutesAgo * 6e4
  const key = ms => { const d = new Date(ms); return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}-${String(d.getDate()).padStart(2, '0')}` }

  const days = {}
  let seed = 7, total = 0
  const random = () => (seed = seed * 16807 % 2147483647) / 2147483647
  for (let i = 150; i >= 0; i--) {
    const r = random(), size = random()
    if (i > 12 && r < 0.3 + i / 500) continue // some quiet days, and a streak at the end
    const words = Math.round((180 + size * 900) * (1.25 - i / 200))
    days[key(at(i))] = { words, seconds: words / 2.4, count: Math.ceil(words / 28), fixes: Math.round(words / 45) }
    total += words
  }
  const share = { Notes: 0.29, WhatsApp: 0.24, Mail: 0.18, Safari: 0.14, Slack: 0.1, 'VS Code': 0.05 }

  const said = [
    [0, 2, 'Notes', 'Video idea: build the app first, then show people the prompt.'],
    [0, 9, 'WhatsApp', 'I’m on my way, see you in ten minutes'],
    [0, 21, 'Mail', 'Thanks for the update. The new version looks great, and I’ll send my notes this afternoon.'],
    [1, 15, 'VS Code', 'Add a button that copies the last dictation, then run the tests.'],
    [1, 64, 'Slack', 'The new version is ready. Can someone test it before the meeting?'],
    [1, 130, 'Notes', 'Shopping list: coffee, rice, tomatoes and a new notebook.'],
    [2, 40, 'WhatsApp', 'Happy birthday! Let’s have dinner this weekend'],
    [2, 95, 'Mail', 'Could we move the meeting to Thursday at three? The rest of the plan works for me.'],
    [3, 30, 'Safari', 'How do I make fresh pasta without a machine?'],
    [3, 160, 'Notes', 'The video needs a shorter start. Show the app working in the first five seconds.'],
  ]
  const state = {
    shortcut: 'fn', language: 'en', fillers: true, smart: true, accessibility: true, microphone: true, problem: '',
    styles: { personal: 'casual', work: 'casual' },
    dictionary: [{ from: 'tiny a s r', to: 'TinyASR' }, { from: 'hold talk', to: 'HoldTalk' }, { from: '', to: 'GitHub' }],
    snippets: [{ from: 'my link', to: 'https://github.com/aiwithenoch/holdtalk' }, { from: 'my email address', to: 'hello@example.com' }],
    scratchpad: 'This is the scratchpad. In the real app you tap the shortcut and talk, and your words land here.',
    days, apps: Object.fromEntries(Object.entries(share).map(([app, part]) => [app, Math.round(total * part)])),
    history: said.map(([d, m, app, text]) => ({ id: at(d, m), text, seconds: text.split(' ').length / 2.4, app, fixes: 0 })),
  }

  const copy = text => navigator.clipboard?.writeText(text).catch(() => {})
  const actions = {
    copy: r => copy(state.history.find(e => e.id === r.id)?.text ?? ''),
    'copy-text': r => copy(r.value),
    delete: r => { state.history = state.history.filter(e => e.id !== r.id) },
    clear: () => { state.history = [] },
    shortcut: r => { state.shortcut = r.value },
    language: r => { state.language = r.value },
    fillers: r => { state.fillers = r.value === 'on' },
    smart: r => { state.smart = r.value === 'on' },
    scratchpad: r => { state.scratchpad = r.value },
    dictionary: r => { state.dictionary = r.pairs },
    snippets: r => { state.snippets = r.pairs },
    style: r => { const [kind, style] = r.value.split('='); state.styles[kind] = style },
  }
  window.webkit = { messageHandlers: { app: { postMessage(message) {
    const r = JSON.parse(message)
    actions[r.action]?.(r)
    if (r.action !== 'scratchpad') setTimeout(() => update(state))
  } } } }
}
