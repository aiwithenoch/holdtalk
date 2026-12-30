//! Settings, words and past dictations, kept only on this Mac.
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

const KEEP: usize = 1000;

#[derive(Clone, Serialize, Deserialize)]
pub struct Entry {
    pub id: u64, // when it was said, ms since 1970
    pub text: String,
    pub seconds: f32,
    #[serde(default)]
    pub app: String,
    #[serde(default)]
    pub fixes: u32,
}

/// A dictionary word (`from` may be empty) or a snippet.
#[derive(Clone, Serialize, Deserialize)]
pub struct Pair {
    #[serde(default)]
    pub from: String,
    pub to: String,
}

/// Totals for one day. They stay when history is cleared.
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Day {
    pub words: u32,
    pub seconds: f32,
    pub count: u32,
    pub fixes: u32,
}

#[derive(Serialize, Deserialize)]
#[serde(default)]
pub struct Store {
    pub shortcut: String,
    pub language: String,
    pub fillers: bool,
    pub smart: bool,
    pub styles: BTreeMap<String, String>, // kind of app -> style
    pub dictionary: Vec<Pair>,
    pub snippets: Vec<Pair>,
    pub scratchpad: String,
    pub days: BTreeMap<String, Day>, // "2026-12-30"
    pub apps: BTreeMap<String, u32>, // words per app
    pub history: Vec<Entry>,         // newest first
}

impl Default for Store {
    fn default() -> Store {
        Store {
            shortcut: "fn".into(),
            language: "en".into(),
            fillers: true,
            smart: true,
            styles: BTreeMap::new(),
            dictionary: Vec::new(),
            snippets: Vec::new(),
            scratchpad: String::new(),
            days: BTreeMap::new(),
            apps: BTreeMap::new(),
            history: Vec::new(),
        }
    }
}

/// The local calendar day of a time in ms.
fn day(ms: u64) -> String {
    #[repr(C)]
    struct Tm {
        first: [i32; 9], // sec, min, hour, mday, mon, year, wday, yday, isdst
        gmtoff: i64,
        zone: *const u8,
    }
    unsafe extern "C" {
        fn localtime_r(t: *const i64, out: *mut Tm) -> *mut Tm;
    }
    let mut t = Tm { first: [0; 9], gmtoff: 0, zone: std::ptr::null() };
    unsafe { localtime_r(&(ms as i64 / 1000), &mut t) };
    format!("{:04}-{:02}-{:02}", t.first[5] + 1900, t.first[4] + 1, t.first[3])
}

fn path() -> PathBuf {
    let home = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_default();
    home.join("Library/Application Support/HoldTalk/holdtalk.json")
}

impl Store {
    pub fn load() -> Store {
        let Ok(b) = std::fs::read(path()) else { return Store::default() };
        let mut s: Store = serde_json::from_slice(&b).unwrap_or_else(|_| {
            let _ = std::fs::rename(path(), path().with_extension("damaged.json")); // never overwrite it
            Store::default()
        });
        if s.days.is_empty() {
            for e in s.history.clone() {
                s.count(&e); // saved by an older version
            }
        }
        s
    }

    pub fn save(&self) -> Result<(), String> {
        use std::os::unix::fs::PermissionsExt;
        let (p, tmp) = (path(), path().with_extension("tmp"));
        std::fs::create_dir_all(p.parent().unwrap())
            .and_then(|_| std::fs::write(&tmp, serde_json::to_vec(self).unwrap()))
            .and_then(|_| std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o600)))
            .and_then(|_| std::fs::rename(&tmp, &p))
            .map_err(|e| format!("Could not save: {e}"))
    }

    fn count(&mut self, e: &Entry) {
        let words = e.text.split_whitespace().count() as u32;
        let d = self.days.entry(day(e.id)).or_default();
        d.words += words;
        d.seconds += e.seconds;
        d.count += 1;
        d.fixes += e.fixes;
        if !e.app.is_empty() {
            *self.apps.entry(e.app.clone()).or_default() += words;
        }
    }

    pub fn add(&mut self, text: &str, seconds: f32, app: String, fixes: u32) {
        let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64);
        let id = self.history.first().map_or(now, |e| now.max(e.id + 1));
        let e = Entry { id, text: text.into(), seconds, app, fixes };
        self.count(&e);
        self.history.insert(0, e);
        self.history.truncate(KEEP);
    }

    pub fn style_for(&self, bundle: &str) -> &str {
        self.styles.get(kind_of_app(bundle)).map_or("formal", |s| s)
    }
}

pub fn kind_of_app(bundle: &str) -> &'static str {
    let b = bundle.to_lowercase();
    let any = |names: &[&str]| names.iter().any(|n| b.contains(n));
    if any(&["whatsapp", "mobilesms", "telegram", "discord", "messenger", "signal"]) {
        "personal"
    } else if any(&["slack", "teams", "zoom", "linear", "notion"]) {
        "work"
    } else if any(&["com.apple.mail", "outlook", "superhuman", "spark"]) {
        "email"
    } else {
        "other"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn totals_survive_and_old_files_load() {
        let mut s: Store = serde_json::from_str(r#"{"shortcut":"fn","language":"en","history":[{"id":1,"text":"hi","seconds":1.0}]}"#).unwrap();
        assert!(s.fillers && s.smart && s.shortcut == "fn" && s.history[0].app.is_empty());
        s.add("one two three", 2.0, "Notes".into(), 1);
        s.add("four", 1.0, "Notes".into(), 0);
        s.history.clear();
        let d = s.days.values().next_back().unwrap();
        assert_eq!((d.words, d.count, d.fixes, s.apps["Notes"]), (4, 2, 1, 4));
        assert_eq!(day(1_798_588_800_000 + 43_200_000), "2026-12-30"); // noon UTC
    }

    #[test]
    fn styles_follow_the_app() {
        let mut s = Store::default();
        s.styles.insert("personal".into(), "casual".into());
        assert_eq!(s.style_for("net.whatsapp.WhatsApp"), "casual");
        assert_eq!(s.style_for("com.apple.mail"), "formal");
    }
}
