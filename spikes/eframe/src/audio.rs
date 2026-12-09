//! Original short synthesized UI cues. Playback is optional and never part of simulation.
use std::{
    io::Write,
    process::{Child, Command, Stdio},
    thread::{self, JoinHandle},
    time::{Duration, Instant},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
        mpsc::{Receiver, RecvTimeoutError, SyncSender, sync_channel},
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

struct Playback {
    child: Child,
    writer: Option<JoinHandle<std::io::Result<()>>>,
    started: Instant,
}

impl Playback {
    fn start(bytes: Vec<u8>) -> Result<Self, String> {
        let mut child = Command::new("paplay")
            .args(["--raw", "--format=s16le", "--rate=24000", "--channels=1"])
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|_| "Optional paplay command unavailable".to_owned())?;
        let Some(mut input) = child.stdin.take() else {
            let _ = child.kill();
            let _ = child.wait();
            return Err("Audio pipe unavailable".into());
        };
        let writer = thread::Builder::new().name("compute-audio-pipe".into())
            .spawn(move || input.write_all(&bytes));
        match writer {
            Ok(writer) => Ok(Self { child, writer: Some(writer), started: Instant::now() }),
            Err(_) => {
                let _ = child.kill();
                let _ = child.wait();
                Err("Audio writer unavailable".into())
            }
        }
    }

    fn finish_writer(&mut self) -> bool {
        self.writer.take().is_some_and(|writer| writer.join().is_ok_and(|r| r.is_ok()))
    }

    fn poll(&mut self) -> Option<Result<(), String>> {
        match self.child.try_wait() {
            Ok(Some(status)) => {
                let written = self.finish_writer();
                Some(if status.success() && written { Ok(()) } else { Err("Audio output unavailable".into()) })
            }
            Ok(None) if self.started.elapsed() < Duration::from_secs(6) => None,
            _ => {
                self.stop();
                Some(Err("Audio output timed out or failed".into()))
            }
        }
    }

    fn stop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
        let _ = self.finish_writer();
    }
}

impl Drop for Playback {
    fn drop(&mut self) {
        if self.writer.is_some() {
            self.stop();
        }
    }
}

fn set_status(status: &Mutex<String>, message: &str) {
    if let Ok(mut state) = status.lock() {
        *state = message.into();
    }
}

fn worker(rx: Receiver<Cue>, enabled: Arc<AtomicBool>, status: Arc<Mutex<String>>) {
    let mut playing: Option<Playback> = None;
    let mut pending = None;
    let mut retry_at = Instant::now();
    loop {
        match rx.recv_timeout(Duration::from_millis(25)) {
            Ok(cue) => pending = Some(cue),
            Err(RecvTimeoutError::Disconnected) => break,
            Err(RecvTimeoutError::Timeout) => {}
        }
        if !enabled.load(Ordering::Relaxed) {
            playing = None;
            pending = None;
            continue;
        }
        if let Some(result) = playing.as_mut().and_then(Playback::poll) {
            playing = None;
            match result {
                Ok(()) => set_status(&status, "Audio output ready"),
                Err(message) => {
                    set_status(&status, &message);
                    retry_at = Instant::now() + Duration::from_secs(2);
                }
            }
        }
        if playing.is_none() && Instant::now() >= retry_at {
            if let Some(cue) = pending.take() {
                match Playback::start(pcm(cue)) {
                    Ok(playback) => playing = Some(playback),
                    Err(message) => {
                        set_status(&status, &message);
                        retry_at = Instant::now() + Duration::from_secs(2);
                    }
                }
            }
        }
    }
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
            let task = thread::Builder::new().name("compute-audio".into())
                .spawn(move || worker(rx, flag, status));
            if task.is_ok() {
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
