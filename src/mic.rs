//! Microphone recording with macOS AudioQueue, which converts any mic to 16 kHz mono for us.
use std::ffi::c_void;
use std::ptr::{null, null_mut};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, Ordering};

const RATE: usize = 16_000;
const MAX_SAMPLES: usize = RATE * 60 * 5; // stop collecting after 5 minutes
const BUFFER_BYTES: u32 = (RATE / 20 * 4) as u32; // 50 ms

#[repr(C)]
struct Format {
    rate: f64,
    id: u32,
    flags: u32,
    bytes_per_packet: u32,
    frames_per_packet: u32,
    bytes_per_frame: u32,
    channels: u32,
    bits: u32,
    reserved: u32,
}

#[repr(C)]
struct Buffer {
    capacity: u32,
    data: *mut c_void,
    size: u32,
    // more fields follow; we only ever use pointers macOS gives us
}

type Queue = *mut c_void;
type Callback = extern "C" fn(*mut c_void, Queue, *mut Buffer, *const c_void, u32, *const c_void);

#[link(name = "AudioToolbox", kind = "framework")]
unsafe extern "C" {
    fn AudioQueueNewInput(f: *const Format, cb: Callback, user: *mut c_void, run_loop: *const c_void, mode: *const c_void, flags: u32, out: *mut Queue) -> i32;
    fn AudioQueueAllocateBuffer(q: Queue, bytes: u32, out: *mut *mut Buffer) -> i32;
    fn AudioQueueEnqueueBuffer(q: Queue, b: *mut Buffer, n: u32, d: *const c_void) -> i32;
    fn AudioQueueStart(q: Queue, at: *const c_void) -> i32;
    fn AudioQueueStop(q: Queue, now: u8) -> i32;
    fn AudioQueueDispose(q: Queue, now: u8) -> i32;
}

static LEVEL: AtomicU32 = AtomicU32::new(0);

/// How loud the microphone is right now, 0 to 1.
pub fn level() -> f64 {
    let rms = f32::from_bits(LEVEL.load(Ordering::Relaxed)).max(1e-5);
    ((20.0 * rms.log10() + 52.0) / 38.0).clamp(0.0, 1.0) as f64 // about -52 to -14 dB
}

static SAMPLES: Mutex<Vec<f32>> = Mutex::new(Vec::new());

extern "C" fn on_audio(_: *mut c_void, q: Queue, b: *mut Buffer, _: *const c_void, _: u32, _: *const c_void) {
    unsafe {
        let pcm = std::slice::from_raw_parts((*b).data as *const f32, (*b).size as usize / 4);
        let rms = (pcm.iter().map(|x| x * x).sum::<f32>() / pcm.len().max(1) as f32).sqrt();
        LEVEL.store(rms.to_bits(), Ordering::Relaxed);
        if let Ok(mut s) = SAMPLES.lock() {
            if s.len() < MAX_SAMPLES {
                s.extend_from_slice(pcm);
            }
        }
        AudioQueueEnqueueBuffer(q, b, 0, null()); // fails harmlessly while stopping
    }
}

pub struct Recording(Queue);

impl Recording {
    pub fn start() -> Result<Recording, String> {
        SAMPLES.lock().unwrap().clear();
        let f = Format {
            rate: RATE as f64,
            id: u32::from_be_bytes(*b"lpcm"),
            flags: 1 | 8, // float, packed
            bytes_per_packet: 4,
            frames_per_packet: 1,
            bytes_per_frame: 4,
            channels: 1,
            bits: 32,
            reserved: 0,
        };
        let ok = |code: i32| if code == 0 { Ok(()) } else { Err(format!("microphone error {code}")) };
        unsafe {
            let mut q = null_mut();
            ok(AudioQueueNewInput(&f, on_audio, null_mut(), null(), null(), 0, &mut q))?;
            let r = Recording(q); // disposed on any early return
            for _ in 0..4 {
                let mut b = null_mut();
                ok(AudioQueueAllocateBuffer(q, BUFFER_BYTES, &mut b))?;
                ok(AudioQueueEnqueueBuffer(q, b, 0, null()))?;
            }
            ok(AudioQueueStart(q, null()))?;
            Ok(r)
        }
    }

    pub fn stop(self) -> Vec<f32> {
        unsafe { AudioQueueStop(self.0, 1) };
        std::mem::take(&mut *SAMPLES.lock().unwrap())
    }
}

impl Drop for Recording {
    fn drop(&mut self) {
        unsafe { AudioQueueDispose(self.0, 1) };
    }
}
