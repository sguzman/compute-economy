# C06A original soundtrack auditions

These compositions are candidates, not approved release assets. The renderer uses the pinned CC0 Meta Piano bank and original authored pitch/timing arrangements and pitched harmonic pads. No sampled music, static, vinyl hiss or recorded ambience is added.

| File | Intended context | Tempo / duration | Musical direction |
|---|---|---|---|
| 01-latent-capital | Main menu | 64 BPM / 120 seconds | D-minor modal voicings, restrained unresolved final harmony, sparse soft piano, subdued evolving pad |
| 02-quiet-infrastructure | Normal gameplay | 72 BPM / ~106.67 seconds | F-major/D-minor related palette, more open suspended harmony, subtle note variations, low pad level |

Four eight-bar sections use related harmonic cycles with varied note timing and occasional upper-register motifs. Circular finite stereo delays wrap the end into the beginning. Playback of the finished tracks is not yet integrated. The render is deterministic for the same FFmpeg decode implementation and toolchain. The workflow emits WAV and OGG, sample license/manifest, hashes and technical measurements. A continuous rendered waveform and successful decoding do not establish musical quality; listening acceptance remains essential.

## Reproduce

From repository root with Rust and FFmpeg installed:

```bash
cd research/audio
rustc --edition=2024 -O render-score.rs -o /tmp/ce-render-score
/tmp/ce-render-score meta-piano auditions
```

See [source bank](meta-piano/README.md) and workflow `.github/workflows/audio-audition.yml`. The audition outputs are not release assets. Do not bundle until accepted and playback tested. Original score and code follow the repository license; the underlying recordings remain CC0.

## Verified audition render
[Run 48440995913](https://github.com/sguzman/compute-economy/actions/runs/48440995913) passed; [audition archive](https://github.com/sguzman/compute-economy/actions/runs/48440995913/artifacts/16352133060) contains both WAV and OGG tracks. Subjective listening remains pending. Artifact is temporary; renderer/source bank are durable.
