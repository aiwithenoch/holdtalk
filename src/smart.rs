//! Smart cleanup with plain rules (English): repeated words, "scratch that", "new line" and spoken lists.
//! When in doubt it leaves the words alone.
use crate::text::{bare, capitalize};

const STUTTERS: [&str; 18] = ["a", "an", "the", "i", "we", "he", "she", "they", "my", "your", "our", "their", "and", "of", "to", "with", "i'm", "it's"];
const PRONOUNS: [&str; 5] = ["i", "we", "he", "she", "they"];
/// After one of these, "new line" or "bullet point" is just something being talked about.
const NAMING: [&str; 22] = ["a", "an", "the", "this", "that", "another", "each", "every", "one", "our", "my", "your", "his", "her", "their", "its", "any", "some", "per", "whole", "brand", "say"];
const NUMBERS: [&str; 10] = ["one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten"];
const ORDINALS: [&str; 10] = ["first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth", "ninth", "tenth"];

fn is_break(w: &str) -> bool {
    w.starts_with('\n')
}

fn ends_sentence(w: &str) -> bool {
    is_break(w) || w.ends_with(['.', '?', '!'])
}

/// Punctuation after the word, or nothing after it at all.
fn pause(w: Option<&String>) -> bool {
    w.is_none_or(|w| is_break(w) || w.ends_with(['.', '?', '!', ',', ';', ':']))
}

fn starts_upper(w: &str) -> bool {
    w.starts_with(char::is_uppercase)
}

fn named(prev: Option<&String>) -> bool {
    prev.is_some_and(|p| !pause(Some(p)) && NAMING.contains(&bare(p).as_str()))
}

fn join(words: &[String]) -> String {
    let mut out = String::new();
    for w in words {
        if !out.is_empty() && !out.ends_with('\n') && !is_break(w) {
            out.push(' ');
        }
        out.push_str(w);
    }
    out.trim().to_string()
}

/// The better text, and how many things were fixed.
pub fn clean(text: &str) -> (String, u32) {
    let words: Vec<String> = text.split_whitespace().map(String::from).collect();
    let (mut out, mut fixes, mut cap, mut i): (Vec<String>, u32, bool, usize) = (Vec::new(), 0, false, 0);
    while i < words.len() {
        let (w, next) = (&words[i], words.get(i + 1));
        let (b, nb) = (bare(w), next.map_or(String::new(), |n| bare(n)));
        let together = !pause(Some(w)); // no punctuation between this word and the next

        if b == "scratch" && nb == "that" && together {
            let after = pause(next) || i + 2 == words.len();
            // the model often writes a capital where the speaker paused
            if pause(out.last()) && after || starts_upper(w) && out.last().is_some_and(|p| !ends_sentence(p)) {
                if out.last().is_some_and(|p| ends_sentence(p) && !is_break(p)) {
                    out.pop();
                }
                while out.last().is_some_and(|p| !ends_sentence(p)) {
                    out.pop();
                }
                fixes += 1;
                cap = true;
                i += 2;
                continue;
            }
        }

        let size = match (b.as_str(), nb.as_str()) {
            ("newline", _) => 1,
            ("new", "line" | "paragraph") if together => 2,
            _ => 0,
        };
        if size > 0 && !named(out.last()) {
            let last = &words[i + size - 1];
            let after = words.get(i + size).map_or(String::new(), |n| bare(n));
            if pause(Some(last)) || !["of", "item", "items", "character", "characters", "manager", "managers"].contains(&after.as_str()) {
                let line = out.iter().rposition(|w| is_break(w)).map_or(0, |p| p + 1);
                let greeting = out.get(line).is_some_and(|w| ["hi", "hey", "hello", "dear"].contains(&bare(w).as_str()));
                if let Some(p) = out.last_mut().filter(|p| p.ends_with(',') && !greeting) {
                    p.pop();
                }
                if !out.is_empty() {
                    if is_break(out.last().unwrap()) {
                        out.pop();
                    }
                    out.push(if nb == "paragraph" && size == 2 { "\n\n" } else { "\n" }.into());
                }
                cap = true;
                i += size;
                continue;
            }
        }

        out.push(if std::mem::take(&mut cap) { capitalize(w) } else { w.clone() });
        fixes += drop_repeat(&mut out);
        i += 1;
    }
    (list(out), fixes)
}

/// "the the" and "we should, we should", but not "very very" or "had had".
fn drop_repeat(out: &mut Vec<String>) -> u32 {
    let n = out.len();
    let same = |a: usize, b: usize| !ends_sentence(&out[a]) && bare(&out[a]) == bare(&out[b]);
    let size = if n >= 2 && same(n - 2, n - 1) && STUTTERS.contains(&bare(&out[n - 1]).as_str()) {
        1
    } else if n >= 4 && same(n - 4, n - 2) && same(n - 3, n - 1) && !pause(Some(&out[n - 4])) && PRONOUNS.contains(&bare(&out[n - 2]).as_str()) {
        2
    } else {
        return 0;
    };
    let first = n - 2 * size;
    if starts_upper(&out[first]) {
        out[n - size] = capitalize(&out[n - size]);
    }
    out.drain(first..first + size);
    1
}

/// Where a list item starts: (first word of the marker, first word of the item).
type Mark = (usize, usize);

fn numbered(w: &[String]) -> Vec<Mark> {
    let mut marks = Vec::new();
    for i in 0..w.len().saturating_sub(1) {
        let k = marks.len();
        let n = bare(&w[i + 1]);
        if bare(&w[i]) != "number" || k >= 10 || (n != NUMBERS[k] && n != (k + 1).to_string()) {
            continue;
        }
        // "she is number one", "our number one goal", "number one is speed"
        let before = i.checked_sub(1).map(|p| &w[p]).filter(|p| !pause(Some(p))).map_or(String::new(), |p| bare(p));
        let after = w.get(i + 2).map_or(String::new(), |a| bare(a));
        let talk = ["is", "am", "are", "was", "were", "be"].contains(&before.as_str())
            || NAMING.contains(&before.as_str())
            || ["'s", "'m", "'re", "’s", "’m", "’re"].iter().any(|e| before.ends_with(e))
            || !pause(Some(&w[i + 1])) && ["is", "was", "in", "on", "for"].contains(&after.as_str());
        if !talk {
            marks.push((i, i + 2));
        }
    }
    marks
}

fn ordinals(w: &[String]) -> Vec<Mark> {
    let mut marks = Vec::new();
    for i in 0..w.len() {
        let (k, b) = (marks.len(), bare(&w[i]));
        let next = k < 10 && b == ORDINALS[k] || k >= 2 && ["finally", "lastly"].contains(&b.as_str());
        if next && w[i].ends_with(',') && (i == 0 || ends_sentence(&w[i - 1]) || w[i - 1].ends_with(':')) {
            marks.push((i, i + 1));
        }
    }
    marks
}

fn bullets(w: &[String]) -> Vec<Mark> {
    (0..w.len().saturating_sub(1))
        .filter(|&i| bare(&w[i]) == "bullet" && bare(&w[i + 1]) == "point" && !named(i.checked_sub(1).map(|p| &w[p])))
        .map(|i| (i, i + 2))
        .collect()
}

fn list(w: Vec<String>) -> String {
    let Some((marks, dots)) = [(numbered(&w), false), (ordinals(&w), false), (bullets(&w), true)].into_iter().find(|(m, _)| m.len() >= 2) else {
        return join(&w);
    };
    let mut lines = Vec::new();
    let intro = join(&w[..marks[0].0]);
    if !intro.is_empty() {
        lines.push(intro.trim_end_matches(',').to_string());
    }
    let one_sentence = |words: &[String]| !words.iter().rev().skip(1).any(|w| ends_sentence(w));
    let mut short = true; // every item so far is a single sentence
    let mut rest = String::new();
    for (k, &(_, from)) in marks.iter().enumerate() {
        let mut item = &w[from..marks.get(k + 1).map_or(w.len(), |m| m.0)];
        if k + 1 == marks.len() {
            // what follows the list is not part of its last item
            let end = item.iter().position(|w| is_break(w) || short && ends_sentence(w));
            if let Some(e) = end {
                rest = join(&item[e + 1..]);
                item = &item[..e + !is_break(&item[e]) as usize];
            }
        }
        short &= one_sentence(item);
        while item.last().is_some_and(|w| is_break(w) || bare(w) == "and") {
            item = &item[..item.len() - 1];
        }
        let mut text = capitalize(&join(item));
        if one_sentence(item) {
            text.truncate(text.trim_end_matches(['.', ',', ';']).len());
        }
        if text.is_empty() {
            return join(&w); // not really a list
        }
        lines.push(if dots { format!("• {text}") } else { format!("{}. {text}", k + 1) });
    }
    if !rest.is_empty() {
        lines.push(rest);
    }
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[track_caller]
    fn is(said: &str, typed: &str) {
        assert_eq!(clean(said).0, typed);
    }

    #[test]
    fn scratch_that() {
        is("Let's meet on Tuesday. Scratch that. Let's meet on Wednesday.", "Let's meet on Wednesday.");
        is("Thanks. Let's meet on Tuesday, scratch that. let's meet on Wednesday.", "Thanks. Let's meet on Wednesday.");
        is("Send it to Sarah Scratch that send it to John.", "Send it to John.");
        is("Hello there. Scratch that.", "");
        for same in ["The dog wants you to scratch that itch.", "I told you to scratch that.", "Cats love it. Scratch that spot."] {
            is(same, same);
        }
    }

    #[test]
    fn repeats() {
        is("I need the, the laptop and and the charger.", "I need the laptop and the charger.");
        is("I think we should, we should go.", "I think we should go.");
        is("We should we should go.", "We should go.");
        assert_eq!(clean("The the end.").1, 1);
        for same in ["It was very very good.", "He had had enough.", "I know that that works.", "I saw her. Her dog ran.", "This is the end. The end is near.", "No no no."] {
            is(same, same);
        }
    }

    #[test]
    fn new_lines() {
        is("Hi, Sarah, new line, thanks for the update. New paragraph. See you tomorrow.", "Hi, Sarah,\nThanks for the update.\n\nSee you tomorrow.");
        is("Hi, Sarah. Newline thanks for the update new paragraph. see you tomorrow.", "Hi, Sarah.\nThanks for the update\n\nSee you tomorrow.");
        is("Milk, new line eggs, new line", "Milk\nEggs");
        for same in ["We are launching a new line of shoes.", "Start a new paragraph here.", "They sell new line items.", "New line of shoes."] {
            is(same, same);
        }
    }

    #[test]
    fn lists() {
        is("I need three things. Number one: milk. Number two: eggs. Number three: bread...", "I need three things.\n1. Milk\n2. Eggs\n3. Bread");
        is("I need number one milk number two eggs and number three bread.", "I need\n1. Milk\n2. Eggs\n3. Bread");
        is("Bullet Point call the bank Bullet Point Book the flight.", "• Call the bank\n• Book the flight");
        is("First, open the app. Second, tap the key. Third, start talking. See you soon.", "1. Open the app\n2. Tap the key\n3. Start talking\nSee you soon.");
        is("My plan: first, finish the video. Second, reply to emails.", "My plan:\n1. Finish the video\n2. Reply to emails");
        is("Number 1, milk. Number 2, eggs. New line. That's all.", "1. Milk\n2. Eggs\nThat's all.");
        for same in ["She is number one and I am number two.", "Our number one goal is speed.", "Number one is speed and number two is cost.", "First, we eat.", "The first time and the second time.", "Add a bullet point and another bullet point."] {
            is(same, same);
        }
    }
}
