//! What happens to the words between hearing and typing: fillers, style, dictionary, snippets.
use crate::store::Pair;

const FILLERS: [&str; 6] = ["um", "uh", "umm", "uhh", "uhm", "erm"];

pub fn bare(w: &str) -> String {
    w.trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase()
}

pub fn capitalize(w: &str) -> String {
    let mut c = w.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().chain(c).collect())
}

fn drop_fillers(text: &str) -> (String, u32) {
    let (mut out, mut n, mut cap): (Vec<String>, u32, bool) = (Vec::new(), 0, false);
    for w in text.split_whitespace() {
        if FILLERS.contains(&bare(w).as_str()) {
            n += 1;
            let sentence_start = out.last().is_none_or(|p| p.ends_with(['.', '?', '!']));
            cap |= sentence_start;
            if let Some(p) = out.last_mut() {
                // "I, um, think" -> "I think"; "it works um." -> "it works."
                if w.ends_with(',') && p.ends_with(',') {
                    p.pop();
                } else if let Some(end) = w.chars().last().filter(|c| ".?!".contains(*c)) {
                    if !sentence_start {
                        while p.ends_with(',') {
                            p.pop();
                        }
                        p.push(end);
                    }
                }
            }
        } else {
            out.push(if std::mem::take(&mut cap) { capitalize(w) } else { w.to_string() });
        }
    }
    (out.join(" "), n)
}

/// Replace whole-word matches of `from`, whatever their case. Counts only real changes.
fn replace(text: &str, from: &str, to: &str) -> (String, u32) {
    let (t, f): (Vec<char>, Vec<char>) = (text.chars().collect(), from.trim().chars().collect());
    if f.is_empty() {
        return (text.into(), 0);
    }
    let same = |a: char, b: char| a == b || a.to_lowercase().eq(b.to_lowercase());
    let (mut out, mut i, mut n) = (String::new(), 0, 0);
    while i < t.len() {
        let end = i + f.len();
        let hit = end <= t.len()
            && (i == 0 || !t[i - 1].is_alphanumeric())
            && (end == t.len() || !t[end].is_alphanumeric())
            && t[i..end].iter().zip(&f).all(|(a, b)| same(*a, *b));
        if hit {
            n += (t[i..end].iter().collect::<String>() != to) as u32;
            out.push_str(to);
            i = end;
        } else {
            out.push(t[i]);
            i += 1;
        }
    }
    (out, n)
}

fn restyle(text: &str, style: &str) -> String {
    let mut s = text.to_string();
    if style != "formal" && s.ends_with('.') && !s.ends_with("..") {
        s.pop();
    }
    if style == "very-casual" { s.to_lowercase() } else { s }
}

pub struct Rules<'a> {
    pub fillers: bool,
    pub smart: bool,
    pub style: &'a str,
    pub dictionary: &'a [Pair],
    pub snippets: &'a [Pair],
}

/// The text to type, and how many things were fixed.
pub fn polish(raw: &str, r: &Rules) -> (String, u32) {
    if let Some(s) = r.snippets.iter().find(|s| !bare(&s.from).is_empty() && bare(&s.from) == bare(raw)) {
        return (s.to.clone(), 0); // only the trigger was said
    }
    let (text, mut fixes) = if r.fillers { drop_fillers(raw) } else { (raw.to_string(), 0) };
    let (text, n) = if r.smart { crate::smart::clean(&text) } else { (text, 0) };
    fixes += n;
    let mut text = restyle(&text, r.style);
    for d in r.dictionary {
        let (t, n) = replace(&text, if d.from.is_empty() { &d.to } else { &d.from }, &d.to);
        text = t;
        fixes += n;
    }
    for s in r.snippets {
        text = replace(&text, &s.from, &s.to).0;
    }
    (text, fixes)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pair(from: &str, to: &str) -> Pair {
        Pair { from: from.into(), to: to.into() }
    }

    fn run(raw: &str, style: &str, d: &[Pair], s: &[Pair]) -> (String, u32) {
        polish(raw, &Rules { fillers: true, smart: true, style, dictionary: d, snippets: s })
    }

    #[test]
    fn fillers() {
        assert_eq!(run("Um, I, uh, think it works um.", "formal", &[], &[]), ("I think it works.".into(), 3));
        assert_eq!(run("Uh hello. Um we can go.", "formal", &[], &[]).0, "Hello. We can go.");
        assert_eq!(run("The umbrella is here.", "formal", &[], &[]), ("The umbrella is here.".into(), 0));
        assert_eq!(run("Um.", "formal", &[], &[]).0, "");
        assert_eq!(polish("um dois", &Rules { fillers: false, smart: false, style: "formal", dictionary: &[], snippets: &[] }).0, "um dois");
    }

    #[test]
    fn dictionary() {
        let d = [pair("", "TinyASR"), pair("whisper flow", "Wispr Flow")];
        assert_eq!(run("Whisper flow and tinyasr.", "formal", &d, &[]), ("Wispr Flow and TinyASR.".into(), 2));
        assert_eq!(run("TinyASR tinyasrs.", "formal", &d, &[]), ("TinyASR tinyasrs.".into(), 0));
        assert_eq!(run("Ask Tinyasr.", "very-casual", &d, &[]).0, "ask TinyASR");
    }

    #[test]
    fn snippets() {
        let s = [pair("my link", "https://example.com/A")];
        assert_eq!(run("My link.", "formal", &[], &s).0, "https://example.com/A");
        assert_eq!(run("Here is my link, thanks.", "very-casual", &[], &s).0, "here is https://example.com/A, thanks");
    }

    #[test]
    fn smart() {
        assert_eq!(run("Um, the the plan. Scratch that. My link.", "formal", &[], &[pair("my link", "https://example.com")]), ("https://example.com.".into(), 3));
        assert_eq!(run("Hi Sam, new line, see you.", "casual", &[], &[]).0, "Hi Sam,\nSee you");
        assert_eq!(polish("the the", &Rules { fillers: true, smart: false, style: "formal", dictionary: &[], snippets: &[] }).0, "the the");
    }

    #[test]
    fn styles() {
        assert_eq!(run("See you. Bye.", "casual", &[], &[]).0, "See you. Bye");
        assert_eq!(run("Is it OK?", "very-casual", &[], &[]).0, "is it ok?");
        assert_eq!(run("Wait...", "casual", &[], &[]).0, "Wait...");
    }
}
