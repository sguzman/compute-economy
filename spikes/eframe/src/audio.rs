//! Original short synthesized UI cues. Playback is optional and never part of simulation.
use std::{
    io::Write,
    process::{Command, Stdio},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
        mpsc::{SyncSender, sync_channel},
    },
};

const RATE: usize = 24_000;

#[derive(Clone, Copy)]
pub enum Cue {
    Closed,
    Installed,
    Won,
    Failed,
}

fn pcm(cue: Cue) -> Vec<u8> {
    // No recorded samples or third-party compositions. Short, quiet two-tone signals.
    let (duration, first, second) = match cue {
        Cue::Closed => (0.12, 440.0, 660.0),
        Cue::Installed => (0.18, 392.0, 784.0),
        Cue::Won => (0.32, 523.25, 783.99),
        Cue::Failed => (0.24, 330.0, 220.0),
    };
    let count = (duration * RATE as f32) as usize;
    let mut output = Vec::with_capacity(count * 2);
    for i in 0..count {
        let t = i as f32 / RATE as f32;
        let envelope = (t / 0.008).min(1.0) * ((duration - t) / 0.045).clamp(0.0, 1.0);
        let blend = (t / duration).clamp(0.0, 1.0);
        let tone = |frequency: f32| (std::f32::consts::TAU * frequency * t).sin();
        let sample = 0.14 * envelope * ((1.0 - blend) * tone(first) + blend * tone(second));
        output.extend_from_slice(&((sample * f32::from(i16::MAX)) as i16).to_le_bytes());
    }
    output
}

fn play_linux(cue: Cue) -> Result<(), String> {
    let mut child = Command::new("paplay")
        .args(["--raw", "--format=s16le", "--rate=24000", "--channels=1"])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| "Optional paplay command unavailable".to_owned())?;
    let written = child.stdin.take().ok_or("Audio pipe unavailable")
        .and_then(|mut input| input.write_all(&pcm(cue)).map_err(|_| "Audio pipe closed"));
    let status = child.wait().map_err(|_| "Audio process failed")?;
    written?;
    if status.success() { Ok(()) } else { Err("Audio output unavailable".into()) }
}

pub struct Audio {
    enabled: Arc<AtomicBool>,
    sender: Option<SyncSender<Cue>>,
    status: Arc<Mutex<String>>,
}

impl Audio {
    pub fn new() -> Self {
        Self {
            enabled: Arc::new(AtomicBool::new(false)),
            sender: None,
            status: Arc::new(Mutex::new(String::new())),
        }
    }

    pub fn enabled(&self) -> bool {
        self.enabled.load(Ordering::Relaxed)
    }

    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled.store(enabled, Ordering::Relaxed);
        if !enabled {
            return;
        }
        if self.sender.is_none() {
            let (tx, rx) = sync_channel(2);
            let flag = Arc::clone(&self.enabled);
            let status = Arc::clone(&self.status);
            let worker = std::thread::Builder::new().name("compute-audio".into()).spawn(move || {
                while let Ok(cue) = rx.recv() {
                    if flag.load(Ordering::Relaxed) {
                        let message = match play_linux(cue) {
                            Ok(()) => "Sound feedback enabled".into(),
                            Err(message) => message,
                        };
                        if let Ok(mut state) = status.lock() {
                            *state = message;
                        }
                    }
                }
            });
            if worker.is_ok() {
                self.sender = Some(tx);
            } else {
                self.enabled.store(false, Ordering::Relaxed);
                return;
            }
        }
        self.play(Cue::Closed);
    }

    pub fn play(&self, cue: Cue) {
        if self.enabled() {
            if let Some(sender) = &self.sender {
                // Never block a frame, even if the sound server is slow.
                let _ = sender.try_send(cue);
            }
        }
    }

    pub fn description(&self) -> String {
        if !self.enabled() {
            return "Enable optional synthesized sound feedback (Linux paplay)".into();
        }
        self.status.lock().map(|status| {
            if status.is_empty() { "Testing optional audio output".into() } else { status.clone() }
        }).unwrap_or_else(|_| "Audio status unavailable".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cues_are_distinct_quiet_bounded_and_deterministic() {
        let cues = [Cue::Closed, Cue::Installed, Cue::Won, Cue::Failed];
        let waves: Vec<_> = cues.iter().map(|cue| pcm(*cue)).collect();
        for (i, wave) in waves.iter().enumerate() {
            assert!(!wave.is_empty() && wave.len() <= RATE * 2);
            assert_eq!(wave, &pcm(cues[i]));
            let samples: Vec<_> = wave.chunks_exact(2).map(|b| i16::from_le_bytes([b[0], b[1]])).collect();
            assert_eq!(samples[0], 0);
            assert!(samples.last().unwrap().abs() < 10);
            assert!(samples.iter().any(|s| s.abs() > 1000));
            assert!(samples.iter().all(|s| s.abs() < 5000));
            assert!(waves[..i].iter().all(|other| other != wave));
        }
    }

    #[test]
    fn muted_audio_does_not_start_worker() {
        let mut audio = Audio::new();
        audio.play(Cue::Won);
        audio.set_enabled(false);
        assert!(!audio.enabled());
        assert!(audio.sender.is_none());
    }
}
