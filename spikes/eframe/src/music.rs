//! Provisional soundtrack playback. Offline WAVs from the original audition score.
//! One stereo stream; scene and volume changes are smoothed on the writer thread.
use std::{fs, io::{self, Read, Write}, path::{Path, PathBuf}, process::{Command, Stdio}, sync::{Arc, Mutex, atomic::{AtomicBool, AtomicU8, Ordering}}, thread::{self, JoinHandle}, time::{Duration, Instant}};
const RATE: usize = 32_000;
const BLOCK: usize = 512;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scene { Title = 0, Game = 1 }
fn read_track(path: &Path) -> io::Result<Vec<[i16;2]>> {
    // Only the canonical 44-byte PCM header written by render-score.rs is accepted.
    let mut data = Vec::new();
    fs::File::open(path)?.take(40_000_045).read_to_end(&mut data)?;
    let invalid = || io::Error::new(io::ErrorKind::InvalidData, "Expected canonical 32kHz stereo PCM WAV");
    if data.len() < 48 || data.len() > 40_000_044 || &data[..4] != b"RIFF"
        || &data[8..16] != b"WAVEfmt " || &data[36..40] != b"data"
        || u32::from_le_bytes(data[16..20].try_into().unwrap()) != 16
        || u16::from_le_bytes(data[20..22].try_into().unwrap()) != 1
        || u16::from_le_bytes(data[22..24].try_into().unwrap()) != 2
        || u32::from_le_bytes(data[24..28].try_into().unwrap()) != RATE as u32
        || u16::from_le_bytes(data[34..36].try_into().unwrap()) != 16
        || u32::from_le_bytes(data[4..8].try_into().unwrap()) as usize != data.len()-8
        || u32::from_le_bytes(data[40..44].try_into().unwrap()) as usize != data.len()-44
        || (data.len()-44)%4 != 0 { return Err(invalid()); }
    Ok(data[44..].chunks_exact(4).map(|b| [i16::from_le_bytes([b[0],b[1]]),i16::from_le_bytes([b[2],b[3]])]).collect())
}
fn approach(v: f32, target: f32, step: f32) -> f32 {
    v + (target-v).clamp(-step,step)
}
struct Mix { position: [usize;2], blend: f32, gain: f32 }
impl Mix {
    fn new(scene: u8) -> Self { Self { position:[0,0],blend: f32::from(scene.min(1)), gain:0.0 } }
    fn block(&mut self, tracks: &[Vec<[i16;2]>;2], scene: u8, volume: u8, out: &mut [u8;BLOCK*4]) {
        for frame in out.chunks_exact_mut(4) {
            self.blend=approach(self.blend,f32::from(scene.min(1)),1.0/(RATE as f32*1.0));
            self.gain=approach(self.gain,f32::from(volume.min(100))/100.0,1.0/(RATE as f32*0.35));
            let a=tracks[0][self.position[0]];
            let b=tracks[1][self.position[1]];
            for c in 0..2 {
                let v=((f32::from(a[c])*(1.0-self.blend)+f32::from(b[c])*self.blend)*self.gain).round() as i16;
                frame[c*2..c*2+2].copy_from_slice(&v.to_le_bytes());
            }
            if self.blend<1.0 { self.position[0]=(self.position[0]+1)%tracks[0].len(); }
            if self.blend>0.0 { self.position[1]=(self.position[1]+1)%tracks[1].len(); }
        }
    }
}
struct State { volume: AtomicU8, scene: AtomicU8, shutdown: AtomicBool, status: Mutex<String> }
fn status(state: &State, msg: &str) { if let Ok(mut s)=state.status.lock() { *s=msg.into(); } }
fn worker(root: PathBuf, state: Arc<State>) {
    let tracks=match (read_track(&root.join("01-latent-capital.wav")),read_track(&root.join("02-quiet-infrastructure.wav"))) {
        (Ok(a),Ok(b))=>Arc::new([a,b]),
        _=>{status(&state,"Soundtrack files missing or invalid; rerun the playtest launcher");return;}
    };
    while !state.shutdown.load(Ordering::Relaxed) {
        if state.volume.load(Ordering::Relaxed)==0 {thread::sleep(Duration::from_millis(50));continue;}
        let mut child=match Command::new("paplay").args(["--raw","--format=s16le","--rate=32000","--channels=2","--latency-msec=100"]).stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::null()).spawn() {
            Ok(c)=>c,Err(_)=>{status(&state,"Music output unavailable (paplay)");return;}
        };
        let Some(mut pipe)=child.stdin.take() else {let _=child.kill();let _=child.wait();return;};
        let shared=Arc::clone(&state);let bank=Arc::clone(&tracks);
        let writer=thread::spawn(move || -> io::Result<()> {
            let mut mix=Mix::new(shared.scene.load(Ordering::Relaxed));
            let mut bytes=[0u8;BLOCK*4];
            loop {
                if shared.shutdown.load(Ordering::Relaxed) {return Ok(());}
                let v=shared.volume.load(Ordering::Relaxed);
                mix.block(&bank,shared.scene.load(Ordering::Relaxed),v,&mut bytes);
                pipe.write_all(&bytes)?;
                if v==0 && mix.gain==0.0 {return Ok(());}
            }
        });
        status(&state,"Provisional soundtrack playing");
        let mut muted_at=None;
        let failed=loop {
            if state.shutdown.load(Ordering::Relaxed) {let _=child.kill();let _=child.wait();break false;}
            if state.volume.load(Ordering::Relaxed)==0 {
                let since=muted_at.get_or_insert_with(Instant::now);
                if since.elapsed()>Duration::from_secs(2) {let _=child.kill();let _=child.wait();break false;}
            } else {muted_at=None;}
            match child.try_wait() {
                Ok(Some(s))=>break !s.success(),
                Ok(None)=>thread::sleep(Duration::from_millis(25)),
                Err(_)=>{let _=child.kill();let _=child.wait();break true;}
            }
        };
        let written=writer.join().is_ok_and(|r|r.is_ok());
        if state.shutdown.load(Ordering::Relaxed) {break;}
        if (failed || !written) && state.volume.load(Ordering::Relaxed)>0 {status(&state,"Music output stopped; mute and re-enable to retry");return;}
        status(&state,"Music muted");
    }
}
pub struct Music { root:PathBuf, state:Arc<State>, worker:Option<JoinHandle<()>> }
impl Music {
    pub fn new() -> Self {
        let root=std::env::var_os("COMPUTE_ECONOMY_MUSIC").map(PathBuf::from)
            .unwrap_or_else(||Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/ce-audio"));
        Self {root,state:Arc::new(State{volume:AtomicU8::new(0),scene:AtomicU8::new(0),shutdown:AtomicBool::new(false),status:Mutex::new(String::new())}),worker:None}
    }
    pub fn volume(&self)->u8 {self.state.volume.load(Ordering::Relaxed)}
    pub fn scene(&self,scene:Scene){self.state.scene.store(scene as u8,Ordering::Relaxed);}
    pub fn set_volume(&mut self,v:u8) {
        self.state.volume.store(v.min(100),Ordering::Relaxed);
        if v==0 {return;}
        if self.worker.as_ref().is_some_and(|t|t.is_finished()) {if let Some(t)=self.worker.take(){let _=t.join();}}
        if self.worker.is_none() {
            let root=self.root.clone();let state=Arc::clone(&self.state);
            match thread::Builder::new().name("ce-music".into()).spawn(move||worker(root,state)) {
                Ok(t)=>self.worker=Some(t),Err(_)=>status(&self.state,"Music worker unavailable"),
            }
        }
    }
    pub fn description(&self)->String {if self.volume()==0 {"Music muted".into()} else {self.state.status.lock().map(|s|if s.is_empty(){"Preparing soundtrack".into()}else{s.clone()}).unwrap_or_default()}}
}
impl Drop for Music {fn drop(&mut self){self.state.shutdown.store(true,Ordering::Relaxed);if let Some(t)=self.worker.take(){let _=t.join();}}}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn mixer_fades_and_wraps_without_clipping(){
        let tracks=[vec![[9000,-9000];7],vec![[-9000,9000];11]];
        let mut m=Mix::new(0);let mut out=[0;BLOCK*4];
        for _ in 0..80 {m.block(&tracks,0,100,&mut out);}
        assert_eq!(m.gain,1.0);assert_eq!(m.blend,0.0);
        assert!(out.chunks_exact(4).all(|b|i16::from_le_bytes([b[0],b[1]])==9000));
        for _ in 0..80 {m.block(&tracks,1,100,&mut out);}
        assert_eq!(m.blend,1.0);assert!(out.chunks_exact(4).all(|b|i16::from_le_bytes([b[0],b[1]])==-9000));
        for _ in 0..80 {m.block(&tracks,1,0,&mut out);}
        assert_eq!(m.gain,0.0);assert!(out.iter().all(|v|*v==0));
        assert!(m.position[0]<7 && m.position[1]<11);
    }
    #[test] fn muted_does_not_start_worker(){let mut m=Music::new();m.set_volume(0);assert!(m.worker.is_none());}
}
