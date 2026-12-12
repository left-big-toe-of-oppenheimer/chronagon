use crate::sim::AudioCue;
use sdl3::audio::{AudioCallback, AudioFormat, AudioSpec, AudioStream, AudioStreamWithCallback};
use sdl3::AudioSubsystem;
use std::sync::mpsc::{self, Receiver, SyncSender};

const SAMPLE_RATE: f32 = 44100.0;
const MAX_CALLBACK_SAMPLES: usize = 4096;

#[derive(Clone, Copy)]
enum Wave {
    Bell,
    Harp,
    Bowl,
    Horn,
    Drum,
    Gong,
    Water,
    Noise,
    Rumble,
}

#[derive(Clone)]
struct Voice {
    wave: Wave,
    freq: f32,
    freq_end: f32,
    amp: f32,
    delay: f32,
    t: f32,
    dur: f32,
    rng: u32,
    lp: f32,
}

struct AmbientBed {
    t: f32,
    rng: u32,
    breeze_lp: f32,
    river_lp1: f32,
    river_lp2: f32,
}

impl AmbientBed {
    fn new() -> Self {
        Self {
            t: 0.0,
            rng: 0x501A_9027,
            breeze_lp: 0.0,
            river_lp1: 0.0,
            river_lp2: 0.0,
        }
    }

    fn next_sample(&mut self, dt: f32) -> f32 {
        self.t += dt;
        // LCG white noise source
        self.rng = self.rng.wrapping_mul(1664525).wrapping_add(1013904223);
        let n1 = ((self.rng >> 16) as f32 / 32768.0) - 1.0;
        self.rng = self.rng.wrapping_mul(1664525).wrapping_add(1013904223);
        let n2 = ((self.rng >> 16) as f32 / 32768.0) - 1.0;

        // Soft low-pass breeze breathing gently on a ~12.5s LFO
        self.breeze_lp += 0.006 * (n1 - self.breeze_lp);
        let breeze_lfo = 0.65 + 0.35 * (self.t * 0.08 * std::f32::consts::TAU).sin();
        let breeze = self.breeze_lp * breeze_lfo * 1.4;

        // Subtle sunlit river shimmer (band-limited gentle trickle)
        self.river_lp1 += 0.045 * (n2 - self.river_lp1);
        self.river_lp2 += 0.012 * (n2 - self.river_lp2);
        let river_band = self.river_lp1 - self.river_lp2;
        let river_lfo = 0.72 + 0.28 * (self.t * 0.23 * std::f32::consts::TAU).sin();
        let river = river_band * river_lfo * 0.55;

        (breeze + river) * 0.035
    }
}

struct SynthCallback {
    cue_rx: Receiver<AudioCue>,
    voices: Vec<Voice>,
    scratch: Vec<f32>,
    ambient: AmbientBed,
}

impl AudioCallback<f32> for SynthCallback {
    fn callback(&mut self, stream: &mut AudioStream, requested: i32) {
        let samples = (requested.max(0) as usize).min(MAX_CALLBACK_SAMPLES);
        while let Ok(cue) = self.cue_rx.try_recv() {
            enqueue_cue_voices(&mut self.voices, cue);
        }

        let buf = &mut self.scratch[..samples];
        let dt = 1.0 / SAMPLE_RATE;

        for sample in buf.iter_mut() {
            let mut mix = self.ambient.next_sample(dt);
            for v in self.voices.iter_mut() {
                if v.delay > 0.0 {
                    v.delay -= dt;
                    continue;
                }
                if v.t >= v.dur {
                    continue;
                }
                let u = (v.t / v.dur).clamp(0.0, 1.0);
                let freq = v.freq + (v.freq_end - v.freq) * u;
                let ph = v.t * freq * std::f32::consts::TAU;

                let (val, env) = match v.wave {
                    Wave::Bell => {
                        let env = (1.0 - u).powf(1.9) * (v.t * 160.0).min(1.0);
                        let s = ph.sin() * 0.68
                            + (ph * 2.01).sin() * 0.24 * (1.0 - u)
                            + (ph * 3.98).sin() * 0.10 * (1.0 - u).powi(2);
                        (s, env)
                    }
                    Wave::Harp => {
                        let env = (1.0 - u).powf(2.4) * (v.t * 240.0).min(1.0);
                        let s = ph.sin() * 0.62
                            + (ph * 2.0).sin() * 0.28 * (1.0 - u).powf(1.5)
                            + (ph * 3.0).sin() * 0.12 * (1.0 - u).powf(2.5);
                        (s, env)
                    }
                    Wave::Bowl => {
                        // Singing bowl: gentle bloom + warm beating partials
                        let attack = (v.t / (v.dur * 0.22).max(0.05)).min(1.0);
                        let env = attack * (1.0 - u).powf(1.35);
                        let s = ph.sin() * 0.52
                            + (ph * 1.003).sin() * 0.34
                            + (ph * 2.756).sin() * 0.16 * (1.0 - u);
                        (s, env)
                    }
                    Wave::Horn => {
                        let attack = (v.t * 24.0).min(1.0);
                        let env = attack * (1.0 - u).powf(1.3);
                        let s = ph.sin() * 0.50
                            + (ph * 2.0).sin() * 0.30
                            + (ph * 3.0).sin() * 0.16
                            + (ph * 4.0).sin() * 0.06 * (1.0 - u);
                        (s, env)
                    }
                    Wave::Drum => {
                        // Deep hearth-drum: fast pitch drop + warm low body
                        let env = (1.0 - u).powf(2.6) * (v.t * 260.0).min(1.0);
                        let drop_freq = v.freq_end + (v.freq - v.freq_end) * (1.0 - u).powf(3.0);
                        let dph = v.t * drop_freq * std::f32::consts::TAU;
                        let s = dph.sin() * 0.85 + (dph * 1.5).sin() * 0.18 * (1.0 - u).powi(2);
                        (s, env)
                    }
                    Wave::Gong => {
                        // Dissonant bronze gong for riot warning
                        let env = (1.0 - u).powf(1.5) * (v.t * 140.0).min(1.0);
                        let s = ph.sin() * 0.42
                            + (ph * 1.414).sin() * 0.28
                            + (ph * 1.732).sin() * 0.18 * (1.0 - u * 0.5)
                            + (ph * 2.38).sin() * 0.14 * (1.0 - u);
                        (s, env)
                    }
                    Wave::Water => {
                        // Filtered rushing water swell
                        let attack = (v.t / (v.dur * 0.25).max(0.05)).min(1.0);
                        let env = attack * (1.0 - u).powf(1.4);
                        v.rng = v.rng.wrapping_mul(1664525).wrapping_add(1013904223);
                        let n = ((v.rng >> 16) as f32 / 32768.0) - 1.0;
                        let alpha = (freq / SAMPLE_RATE * 2.2).clamp(0.008, 0.25);
                        v.lp += alpha * (n - v.lp);
                        (v.lp * 2.2, env)
                    }
                    Wave::Rumble => {
                        let env = (1.0 - u).powf(1.7) * (v.t * 120.0).min(1.0);
                        v.rng = v.rng.wrapping_mul(1664525).wrapping_add(1013904223);
                        let n = ((v.rng >> 16) as f32 / 32768.0) - 1.0;
                        (ph.sin() * 0.70 + n * 0.32, env)
                    }
                    Wave::Noise => {
                        let env = (1.0 - u).powf(1.8) * (v.t * 140.0).min(1.0);
                        v.rng = v.rng.wrapping_mul(1664525).wrapping_add(1013904223);
                        let n = ((v.rng >> 16) as f32 / 32768.0) - 1.0;
                        (n * 0.70 + ph.sin() * 0.30, env)
                    }
                };
                mix += val * env * v.amp;
                v.t += dt;
            }
            *sample = (mix * 0.55).clamp(-0.95, 0.95);
        }
        self.voices.retain(|v| v.t < v.dur);

        let _ = stream.put_data_f32(buf);
    }
}

pub struct AudioEngine {
    _stream: Option<AudioStreamWithCallback<SynthCallback>>,
    cue_tx: Option<SyncSender<AudioCue>>,
}

impl AudioEngine {
    pub fn new(subsystem: Option<AudioSubsystem>) -> Self {
        let mut cue_tx = None;
        let stream = subsystem.and_then(|audio| {
            let (tx, rx) = mpsc::sync_channel(64);
            let spec = AudioSpec {
                freq: Some(SAMPLE_RATE as i32),
                channels: Some(1),
                format: Some(AudioFormat::f32_sys()),
            };
            let cb = SynthCallback {
                cue_rx: rx,
                voices: Vec::with_capacity(64),
                scratch: vec![0.0_f32; MAX_CALLBACK_SAMPLES],
                ambient: AmbientBed::new(),
            };
            match audio.open_playback_stream(&spec, cb) {
                Ok(s) => {
                    let _ = s.resume();
                    cue_tx = Some(tx);
                    Some(s)
                }
                Err(_) => None,
            }
        });
        Self {
            _stream: stream,
            cue_tx,
        }
    }

    pub fn play(&self, cue: AudioCue) {
        if let Some(tx) = &self.cue_tx {
            let _ = tx.try_send(cue);
        }
    }
}

fn enqueue_cue_voices(v: &mut Vec<Voice>, cue: AudioCue) {
    if v.len() > 48 {
        return;
    }
    let mut add_d = |wave, freq, freq_end, amp, dur, delay| {
            v.push(Voice {
                wave,
                freq,
                freq_end,
                amp,
                delay,
                t: 0.0,
                dur,
                rng: (freq as u32).wrapping_mul(9781) ^ 0xA5A5_1234,
                lp: 0.0,
            });
        };

        match cue {
            AudioCue::EpochBell(phase) => {
                // Warm pastoral D-major pentatonic scale: D4, E4, G4, A4
                let notes = [293.66, 329.63, 392.00, 440.00];
                let f = notes[phase % 4];
                add_d(Wave::Bell, f, f * 0.997, 0.28, 1.05, 0.0);
                add_d(Wave::Bowl, f * 0.5, f * 0.5, 0.10, 0.85, 0.02);
            }
            AudioCue::PipeLinked => {
                add_d(Wave::Harp, 440.0, 587.33, 0.22, 0.26, 0.0);
                add_d(Wave::Bell, 587.33, 587.33, 0.16, 0.36, 0.04);
            }
            AudioCue::UnitDispatched => {
                add_d(Wave::Harp, 523.25, 440.0, 0.18, 0.18, 0.0);
            }
            AudioCue::MechanismShift => {
                add_d(Wave::Rumble, 125.0, 72.0, 0.32, 0.34, 0.0);
                add_d(Wave::Bell, 220.0, 196.0, 0.18, 0.30, 0.04);
            }
            AudioCue::AbilityUnlocked => {
                add_d(Wave::Harp, 440.0, 440.0, 0.22, 0.45, 0.0);
                add_d(Wave::Harp, 554.37, 554.37, 0.20, 0.50, 0.07);
                add_d(Wave::Bell, 659.25, 659.25, 0.20, 0.65, 0.14);
            }
            AudioCue::FireworkBurst => {
                add_d(Wave::Noise, 820.0, 180.0, 0.38, 0.48, 0.0);
                add_d(Wave::Drum, 145.0, 55.0, 0.34, 0.40, 0.0);
            }
            AudioCue::Earthquake => {
                add_d(Wave::Rumble, 68.0, 38.0, 0.50, 1.05, 0.0);
            }
            AudioCue::IronRain => {
                add_d(Wave::Noise, 1200.0, 260.0, 0.35, 0.65, 0.0);
                add_d(Wave::Bell, 310.0, 180.0, 0.24, 0.50, 0.05);
            }
            AudioCue::RiotMisfire => {
                add_d(Wave::Gong, 185.0, 155.0, 0.30, 0.34, 0.0);
                add_d(Wave::Horn, 196.0, 148.0, 0.24, 0.30, 0.03);
            }
            AudioCue::GreaterEventStart => {
                add_d(Wave::Horn, 110.0, 108.0, 0.40, 1.25, 0.0);
                add_d(Wave::Horn, 164.81, 162.0, 0.28, 1.15, 0.08);
            }
            AudioCue::GreaterEventWin | AudioCue::ObjectiveComplete => {
                add_d(Wave::Harp, 293.66, 293.66, 0.22, 0.60, 0.0);
                add_d(Wave::Bell, 440.0, 440.0, 0.24, 0.75, 0.08);
                add_d(Wave::Bell, 554.37, 554.37, 0.22, 0.85, 0.16);
                add_d(Wave::Bell, 659.25, 659.25, 0.20, 0.95, 0.24);
            }

            // --- 6 Fundamental World Event Signatures ---
            AudioCue::EventAbyssalTide => {
                // Warm fog-horn fifth (D2 + A2) over a gentle tide swell
                add_d(Wave::Horn, 73.42, 72.5, 0.42, 1.65, 0.0);
                add_d(Wave::Horn, 110.0, 109.0, 0.30, 1.55, 0.12);
                add_d(Wave::Water, 420.0, 240.0, 0.22, 1.30, 0.0);
            }
            AudioCue::EventStillness => {
                // Singing bowl shimmer (D4 -> A4 -> E5)
                add_d(Wave::Bowl, 293.66, 293.66, 0.30, 1.85, 0.0);
                add_d(Wave::Bowl, 440.00, 440.00, 0.24, 1.75, 0.18);
                add_d(Wave::Bowl, 659.25, 659.25, 0.18, 1.60, 0.36);
            }
            AudioCue::EventIvoryWarden => {
                // Noble warm brass call (D3 -> A3 -> D4)
                add_d(Wave::Horn, 146.83, 146.83, 0.34, 0.42, 0.0);
                add_d(Wave::Horn, 220.00, 220.00, 0.34, 0.44, 0.22);
                add_d(Wave::Horn, 293.66, 292.00, 0.38, 0.95, 0.44);
            }
            AudioCue::EventHighTide => {
                // Rushing water swell + low timber bridge creak
                add_d(Wave::Water, 950.0, 320.0, 0.42, 1.45, 0.0);
                add_d(Wave::Rumble, 148.0, 86.0, 0.32, 0.72, 0.15);
                add_d(Wave::Water, 620.0, 260.0, 0.28, 1.10, 0.38);
            }
            AudioCue::EventGoldenGust => {
                // Rising D-major pentatonic harp arpeggio
                let notes = [293.66, 329.63, 369.99, 440.00, 493.88, 587.33];
                for (idx, &f) in notes.iter().enumerate() {
                    add_d(Wave::Harp, f, f, 0.24, 0.65, idx as f32 * 0.075);
                }
            }
            AudioCue::EventBelfryOmen => {
                // Resonant double iron bell toll
                add_d(Wave::Bell, 146.83, 145.5, 0.38, 1.15, 0.0);
                add_d(Wave::Bell, 220.00, 218.5, 0.22, 0.95, 0.02);
                add_d(Wave::Bell, 146.83, 145.0, 0.40, 1.35, 0.56);
                add_d(Wave::Bell, 220.00, 218.0, 0.24, 1.10, 0.58);
            }
            AudioCue::EventProgressTick => {
                // Crisp uplifting 2-note wooden bell chime
                add_d(Wave::Bell, 440.0, 440.0, 0.20, 0.28, 0.0);
                add_d(Wave::Bell, 587.33, 587.33, 0.22, 0.38, 0.06);
            }
            AudioCue::EventFailed => {
                // Solemn descending minor horn + gentle low rumble
                add_d(Wave::Horn, 174.61, 170.0, 0.32, 0.50, 0.0);
                add_d(Wave::Horn, 146.83, 142.0, 0.32, 0.55, 0.24);
                add_d(Wave::Horn, 110.00, 106.0, 0.36, 0.90, 0.48);
                add_d(Wave::Rumble, 78.0, 48.0, 0.28, 0.95, 0.15);
            }

            // --- Edge-Triggered Realm State Alerts ---
            AudioCue::RiotStarted => {
                // Dissonant bronze gong double-strike
                add_d(Wave::Gong, 185.0, 176.0, 0.40, 0.95, 0.0);
                add_d(Wave::Gong, 196.0, 184.0, 0.32, 0.85, 0.03);
                add_d(Wave::Gong, 174.61, 165.0, 0.36, 1.05, 0.24);
            }
            AudioCue::StabilityCritical => {
                // Deep double hearth-drum (heartbeat warning)
                add_d(Wave::Drum, 76.0, 44.0, 0.52, 0.34, 0.0);
                add_d(Wave::Drum, 72.0, 40.0, 0.56, 0.46, 0.26);
            }
            AudioCue::PolityCollapsed => {
                // Solemn descending toll (A3 -> F3 -> D3 -> A2)
                add_d(Wave::Bell, 220.00, 218.0, 0.34, 0.70, 0.0);
                add_d(Wave::Bell, 174.61, 173.0, 0.34, 0.75, 0.32);
                add_d(Wave::Bell, 146.83, 145.0, 0.36, 0.85, 0.64);
                add_d(Wave::Bell, 110.00, 108.0, 0.40, 1.35, 0.96);
            }
            AudioCue::AscensionNear => {
                // Luminous D-major-9th shimmer (D4, F#4, A4, C#5, E5)
                let chord = [293.66, 369.99, 440.00, 554.37, 659.25];
                for (idx, &f) in chord.iter().enumerate() {
                    add_d(Wave::Bowl, f, f, 0.18, 1.35, idx as f32 * 0.08);
                    add_d(Wave::Harp, f * 2.0, f * 2.0, 0.10, 0.55, idx as f32 * 0.08);
                }
            }
        }
}
