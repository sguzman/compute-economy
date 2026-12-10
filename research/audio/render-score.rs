//! Offline candidate score renderer. Original phrases over CC0 recorded piano.
//! No noise source, real-time engine dependency, network or copyrighted melody.
use std::{collections::HashMap, env, f32::consts::TAU, fs, io::{self, Write}, path::Path, process::Command};

const RATE: usize = 32_000;
const BARS: usize = 32;
type Stereo = [f32; 2];

#[derive(Clone, Copy)]
struct Chord {
    root: &'static str,
    tones: [&'static str; 3],
    midi: [u8; 3],
}

const DARK: [Chord; 8] = [
    Chord {root:"D3", tones:["A3","F4","E4"], midi:[50,57,64]},
    Chord {root:"D3", tones:["A3","D4","F4"], midi:[50,57,65]},
    Chord {root:"F3", tones:["A3","C4","G4"], midi:[53,60,67]},
    Chord {root:"A2", tones:["A3","C4","E4"], midi:[45,60,64]},
    Chord {root:"D3", tones:["A3","F4","E4"], midi:[50,57,64]},
    Chord {root:"F3", tones:["A3","D4","G4"], midi:[53,57,67]},
    Chord {root:"A2", tones:["C4","E4","G4"], midi:[45,60,67]},
    Chord {root:"A2", tones:["A3","D4","E4"], midi:[45,62,64]},
];
const WARM: [Chord; 8] = [
    Chord {root:"F3", tones:["A3","C4","G4"], midi:[53,60,67]},
    Chord {root:"F3", tones:["C4","E4","A4"], midi:[53,60,64]},
    Chord {root:"D3", tones:["A3","E4","F4"], midi:[50,57,64]},
    Chord {root:"A2", tones:["C4","E4","G4"], midi:[45,60,64]},
    Chord {root:"F3", tones:["A3","C4","E4"], midi:[53,60,64]},
    Chord {root:"D3", tones:["A3","D4","G4"], midi:[50,57,67]},
    Chord {root:"A2", tones:["C4","E4","A4"], midi:[45,60,64]},
    Chord {root:"F3", tones:["A3","C4","G4"], midi:[53,60,67]},
];

fn decode(bank: &Path, note: &str) -> Vec<f32> {
    let path = bank.join(format!("INSPiano_Vel01_{note}_01.ogg"));
    let output = Command::new("ffmpeg")
        .args(["-nostdin","-v","error","-i"]).arg(path)
        .args(["-ac","1","-ar","32000","-f","f32le","-"])
        .output().expect("ffmpeg available");
    assert!(output.status.success(), "sample decode {note}: {}", String::from_utf8_lossy(&output.stderr));
    assert_eq!(output.stdout.len()%4, 0);
    let mut data: Vec<f32> = output.stdout.chunks_exact(4)
        .map(|b| f32::from_le_bytes(b.try_into().unwrap())).collect();
    assert!(data.len() > RATE/4 && data.iter().all(|v| v.is_finite()), "invalid sample {note}");
    // Preserve relative envelopes but tame the source's highest harmonics.
    let mut low=0.0;
    for v in &mut data { low += 0.32*(*v-low); *v=low; }
    let peak=data.iter().fold(0.0_f32, |p,v| p.max(v.abs()));
    assert!(peak>0.001);
    for v in &mut data { *v /= peak; }
    data
}

fn piano(out: &mut [Stereo], sample: &[f32], start: f32, gain: f32, pan: f32, hold: f32) {
    let offset=(start*RATE as f32).round() as usize;
    let count=sample.len().min((hold*RATE as f32) as usize);
    let len=out.len();
    let left=((1.0-pan)*0.5).sqrt()*gain;
    let right=((1.0+pan)*0.5).sqrt()*gain;
    for (i,s) in sample.iter().copied().take(count).enumerate() {
        let t=i as f32/RATE as f32;
        let fade=(t/0.025).min(1.0)*((count-i-1) as f32/(0.55*RATE as f32)).min(1.0);
        let v=s*fade;
        let target=&mut out[(offset+i)%len];
        target[0]+=v*left; target[1]+=v*right;
    }
}

fn pad(out: &mut [Stereo], chord: Chord, start: f32, duration: f32, gain: f32) {
    let offset=(start*RATE as f32).round() as usize;
    let count=(duration*RATE as f32).round() as usize;
    let len=out.len();
    for i in 0..count {
        let t=i as f32/RATE as f32;
        let envelope=(std::f32::consts::PI*t/duration).sin().max(0.0).powi(2);
        let mut voice=[0.0_f32;2];
        for (n,midi) in chord.midi.iter().enumerate() {
            let hz=440.0*2.0_f32.powf((*midi as f32-69.0)/12.0);
            let ph=TAU*hz*t;
            let v=ph.sin()+0.10*(2.0*ph).sin();
            let pan=0.28*(n as f32-1.0);
            voice[0]+=v*(1.0-pan); voice[1]+=v*(1.0+pan);
        }
        let target=&mut out[(offset+i)%len];
        for c in 0..2 { target[c]+=gain*envelope*voice[c]/3.0; }
    }
}

fn render(bank: &HashMap<&str,Vec<f32>>, dark: bool, path: &Path) -> io::Result<()> {
    let bpm=if dark {64.0_f32} else {72.0};
    let beat=60.0/bpm;
    let bar=4.0*beat;
    let len=(BARS as f32*bar*RATE as f32).round() as usize;
    let mut dry=vec![[0.0_f32;2];len];
    let chords=if dark {DARK} else {WARM};
    for i in 0..BARS {
        let section=i/8;
        let chord=chords[i%8];
        let t=i as f32*bar;
        let root_gain=if dark {0.16} else {0.13};
        // Sparse bass and offset voicings; alternate patterns across four sections.
        piano(&mut dry,&bank[chord.root],t,root_gain,-0.15,bar*1.15);
        piano(&mut dry,&bank[chord.tones[0]],t+beat*(if section%2==0 {0.48} else {0.75}),0.12,-0.26,bar);
        piano(&mut dry,&bank[chord.tones[1]],t+beat*(if i%2==0 {1.42} else {1.75}),0.105,0.22,bar);
        if (i+section)%3 != 2 {
            piano(&mut dry,&bank[chord.tones[2]],t+beat*(if section==2 {2.25} else {2.85}),0.075,0.38,bar*0.85);
        }
        if section==2 && i%2==0 {
            piano(&mut dry,&bank[if dark {"D4"} else {"A4"}],t+3.43*beat,0.052,0.05,bar);
        }
        pad(&mut dry,chord,t,bar*1.35,if dark {0.042} else {0.025});
    }
    // Circular, stereo-crossed finite delay taps. Wet tails wrap into the
    // opening, allowing a continuous loop instead of a hard reset or silence.
    let mut mixed=dry.clone();
    for (seconds,gain) in [(0.173_f32,0.13_f32),(0.319,0.10),(0.521,0.075),(0.857,0.048),(1.379,0.026)] {
        let offset=(seconds*RATE as f32) as usize;
        for (i,frame) in mixed.iter_mut().enumerate() {
            let source=dry[(i+len-offset)%len];
            frame[0]+=gain*source[1]; frame[1]+=gain*source[0];
        }
    }
    assert!(mixed.iter().flatten().all(|v| v.is_finite()));
    let peak=mixed.iter().flatten().fold(0.0_f32, |p,v| p.max(v.abs()));
    assert!(peak>0.03);
    let scale=0.30/peak;
    let rms=(mixed.iter().flatten().map(|v| (f64::from(*v)*f64::from(scale)).powi(2)).sum::<f64>()/(len*2) as f64).sqrt();
    let seam=(0..2).map(|c| ((mixed[0][c]-mixed[len-1][c])*scale).abs()).fold(0.0_f32,f32::max);
    assert!(seam<0.06,"loop seam {seam}");
    assert!(rms>0.005 && rms<0.20,"unexpected RMS {rms}");
    let mut output=io::BufWriter::new(fs::File::create(path)?);
    let bytes=(len*4) as u32;
    output.write_all(b"RIFF")?; output.write_all(&(36+bytes).to_le_bytes())?;
    output.write_all(b"WAVEfmt ")?; output.write_all(&16u32.to_le_bytes())?;
    output.write_all(&1u16.to_le_bytes())?; output.write_all(&2u16.to_le_bytes())?;
    output.write_all(&(RATE as u32).to_le_bytes())?; output.write_all(&(RATE as u32*4).to_le_bytes())?;
    output.write_all(&4u16.to_le_bytes())?; output.write_all(&16u16.to_le_bytes())?;
    output.write_all(b"data")?; output.write_all(&bytes.to_le_bytes())?;
    for frame in mixed { for v in frame { output.write_all(&((v*scale*32767.0).round() as i16).to_le_bytes())?; } }
    output.flush()?;
    println!("{} duration={:.3}s peak=0.300 rms={rms:.6} loop_seam={seam:.6}",path.display(),len as f64/RATE as f64);
    Ok(())
}

fn main() -> io::Result<()> {
    let args: Vec<_>=env::args_os().collect();
    assert_eq!(args.len(),3,"usage: render-score SAMPLE_BANK OUTPUT_DIR");
    let source=Path::new(&args[1]); let out=Path::new(&args[2]);
    fs::create_dir_all(out)?;
    let bank: HashMap<_,_>=["A2","D3","F3","A3","C4","D4","E4","F4","G4","A4"].into_iter().map(|n|(n,decode(source,n))).collect();
    render(&bank,true,&out.join("01-latent-capital.wav"))?;
    render(&bank,false,&out.join("02-quiet-infrastructure.wav"))?;
    Ok(())
}
