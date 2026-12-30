// Makes the website: the landing page, and the demo from the app's own page. Run: node demo/build.mjs
import { copyFileSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs'

const read = name => readFileSync(new URL(name, import.meta.url), 'utf8')
let page = read('../src/ui.html')
const swap = (from, to) => {
  if (page.split(from).length !== 2) throw new Error(`Expected exactly once in src/ui.html: ${from}`)
  page = page.replace(from, () => to)
}

swap('<title>HoldTalk</title>', `<title>HoldTalk demo</title>
<meta name="viewport" content="width=device-width,initial-scale=1">
<meta name="description" content="Click through HoldTalk, an open-source dictation app that runs on your own computer.">`)
swap('</style>', `nav p a{color:var(--accent);font-weight:600}
@media(max-width:760px){
body{flex-direction:column;height:100dvh}
nav{width:auto;display:grid;grid-template-columns:repeat(4,1fr);gap:2px;padding:10px}
nav .logo{grid-column:1/3;padding:4px 8px}nav p{grid-column:3/5;grid-row:1;padding:0;font-size:11px;line-height:1.35}nav hr{display:none}
nav button{flex-direction:column;gap:3px;padding:7px 2px;font-size:12px;text-align:center}
main{border-radius:14px 14px 0 0;border-width:1px 0 0;padding:24px 18px 40px}
.tiles{grid-template-columns:1fr 1fr}.two,.styles{grid-template-columns:1fr}
.panel:has(.heat){overflow-x:auto}.row span{opacity:1}
form{flex-direction:column;align-items:stretch}form input,form textarea{flex:none}
}
</style>`)
swap('<p>Speech stays on this Mac. Powered by TinyASR.</p>',
  '<p>This is a demo with made-up data. <a href="https://github.com/aiwithenoch/holdtalk">Get HoldTalk on GitHub</a></p>')
swap('are kept on this Mac only', 'are kept on your computer only')
swap('<script>', `<script>\n${read('sample.js')}</script>\n<script>`)

// the prompts live in the README only
const readme = read('../README.md')
const landing = read('landing.html').replace(/\{\{(\w+)\}\}/g, (_, system) => {
  const prompt = readme.match(new RegExp(`### ${system}\\n\\n> (.+)`))?.[1]
  if (!prompt) throw new Error(`No prompt for ${system} in README.md`)
  return prompt.replace(/&/g, '&amp;').replace(/"/g, '&quot;')
})

mkdirSync(new URL('dist/demo/', import.meta.url), { recursive: true })
writeFileSync(new URL('dist/index.html', import.meta.url), landing)
writeFileSync(new URL('dist/demo/index.html', import.meta.url), page)
for (const file of ['video.mp4', 'video.jpg']) copyFileSync(new URL(file, import.meta.url), new URL(`dist/${file}`, import.meta.url))
console.log('Made demo/dist: / and /demo')
