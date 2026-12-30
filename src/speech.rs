//! Speech to text with TinyASR, fully on this Mac.
use std::path::Path;
use tinyasr::{DEFAULT_BEAM, Models, Transcription};

/// Load the speech model (English, Spanish, Italian, Portuguese) and the voice detector from `dir`.
pub fn load(dir: &Path) -> Result<Models, String> {
    let mut m = Models::load_file(dir.join("speech.tzf"), dir.join("silero_vad.onnx"))?;
    m.set_threads(4); // every Apple Silicon Mac has at least 4 performance cores
    Ok(m)
}

/// `lang`: "en", "es", "it" or "pt". `pcm`: 16 kHz mono. Returns an empty string when there is no speech.
pub fn transcribe(m: &Models, lang: &str, pcm: &[f32]) -> Result<String, String> {
    let mut t = Transcription::new(m, lang, DEFAULT_BEAM)?;
    t.push(pcm);
    t.finish();
    let mut out = String::new();
    for w in t.flatten() {
        if !w.join && !out.is_empty() {
            out.push(' ');
        }
        out.push_str(&w.text);
    }
    Ok(out.trim().to_string())
}

/// Samples of a 32-bit float, 16 kHz mono WAV file (for `--transcribe`).
pub fn read_wav(path: &str) -> Result<Vec<f32>, String> {
    let b = std::fs::read(path).map_err(|e| e.to_string())?;
    let mut i = 12;
    while i + 8 <= b.len() {
        let n = u32::from_le_bytes(b[i + 4..i + 8].try_into().unwrap()) as usize;
        if &b[i..i + 4] == b"data" {
            let end = (i + 8 + n).min(b.len());
            return Ok(b[i + 8..end].chunks_exact(4).map(|c| f32::from_le_bytes(c.try_into().unwrap())).collect());
        }
        i += 8 + n + (n & 1);
    }
    Err("no audio data in file".into())
}
