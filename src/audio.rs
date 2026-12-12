use crate::sim::AudioCue;
use sdl3::audio::{AudioCallback, AudioFormat, AudioSpec, AudioStream, AudioStreamWithCallback};
use sdl3::AudioSubsystem;
use std::sync::{Arc, Mutex};

const SAMPLE_RATE: f32 = 44100.0;

#[derive(Clone, Copy)]
enum Wave {
    Bell,
    Sine,
    Noise,
    Horn,
    Rumble,
}

#[derive(Clone)]
struct Voice {
    wave: Wave,
    freq: f32,
    freq_end: f32,
    amp: f32,
    t: f32,
    dur: f32,
    rng: u32,
}

struct SynthCallback {
    voices: Arc<Mutex<Vec<Voice>>>,
}

impl AudioCallback<f32> for SynthCallback {
    fn callback(&mut self, stream: &mut AudioStream, requested: i32) {
        let samples = (requested as usize).min(4096);
        let mut buf = vec![0.0_f32; samples];
        let dt = 1.0 / SAMPLE_RATE;

        if let Ok(mut voices) = self.voices.lock() {
            for sample in &mut buf {
                let mut mix = 0.0_f32;
                for v in voices.iter_mut() {
                    if v.t >= v.dur {
                        continue;
                    }
                    let u = (v.t / v.dur).clamp(0.0, 1.0);
                    let env = (1.0 - u).powf(1.8) * (v.t * 140.0).min(1.0);
                    let freq = v.freq + (v.freq_end - v.freq) * u;
                    let ph = v.t * freq * std::f32::consts::TAU;
                    let val = match v.wave {
                        Wave::Sine => ph.sin(),
                        Wave::Bell => {
                            ph.sin() * 0.65
                                + (ph * 2.02).sin() * 0.25 * (1.0 - u)
                                + (ph * 3.98).sin() * 0.12 * (1.0 - u).powi(2)
                        }
                        Wave::Horn => {
                            ph.sin() * 0.5 + (ph * 2.0).sin() * 0.3 + (ph * 3.0).sin() * 0.2
                        }
                        Wave::Rumble => {
                            v.rng = v.rng.wrapping_mul(1664525).wrapping_add(1013904223);
                            let n = ((v.rng >> 16) as f32 / 32768.0) - 1.0;
                            ph.sin() * 0.7 + n * 0.35
                        }
                        Wave::Noise => {
                            v.rng = v.rng.wrapping_mul(1664525).wrapping_add(1013904223);
                            let n = ((v.rng >> 16) as f32 / 32768.0) - 1.0;
                            n * 0.7 + ph.sin() * 0.3
                        }
                    };
                    mix += val * env * v.amp;
                    v.t += dt;
                }
                *sample = (mix * 0.55).clamp(-0.95, 0.95);
            }
            voices.retain(|v| v.t < v.dur);
        }

        let _ = stream.put_data_f32(&buf);
    }
}

pub struct AudioEngine {
    _stream: Option<AudioStreamWithCallback<SynthCallback>>,
    voices: Arc<Mutex<Vec<Voice>>>,
}

impl AudioEngine {
    pub fn new(subsystem: Option<AudioSubsystem>) -> Self {
        let voices = Arc::new(Mutex::new(Vec::new()));
        let stream = subsystem.and_then(|audio| {
            let spec = AudioSpec {
                freq: Some(SAMPLE_RATE as i32),
                channels: Some(1),
                format: Some(AudioFormat::f32_sys()),
            };
            let cb = SynthCallback {
                voices: Arc::clone(&voices),
            };
            match audio.open_playback_stream(&spec, cb) {
                Ok(s) => {
                    let _ = s.resume();
                    Some(s)
                }
                Err(_) => None,
            }
        });
        Self {
            _stream: stream,
            voices,
        }
    }

    pub fn play(&self, cue: AudioCue) {
        let Ok(mut v) = self.voices.lock() else {
            return;
        };
        if v.len() > 28 {
            return;
        }
        let mut add = |wave, freq, freq_end, amp, dur| {
            v.push(Voice {
                wave,
                freq,
                freq_end,
                amp,
                t: 0.0,
                dur,
                rng: (freq as u32).wrapping_mul(9781) ^ 0xA5A5_1234,
            });
        };
        match cue {
            AudioCue::EpochBell(phase) => {
                let notes = [293.66, 349.23, 392.00, 440.00]; // D4, F4, G4, A4 gothic minor
                let f = notes[phase % 4];
                add(Wave::Bell, f, f * 0.996, 0.32, 0.95);
            }
            AudioCue::PipeLinked => {
                add(Wave::Sine, 440.0, 660.0, 0.26, 0.22);
                add(Wave::Bell, 660.0, 660.0, 0.18, 0.35);
            }
            AudioCue::UnitDispatched => {
                add(Wave::Sine, 520.0, 390.0, 0.20, 0.14);
            }
            AudioCue::MechanismShift => {
                add(Wave::Rumble, 120.0, 70.0, 0.36, 0.35);
                add(Wave::Bell, 220.0, 195.0, 0.18, 0.28);
            }
            AudioCue::AbilityUnlocked => {
                add(Wave::Bell, 523.25, 523.25, 0.25, 0.45);
                add(Wave::Bell, 659.25, 659.25, 0.22, 0.55);
                add(Wave::Bell, 783.99, 783.99, 0.20, 0.65);
            }
            AudioCue::FireworkBurst => {
                add(Wave::Noise, 820.0, 180.0, 0.42, 0.48);
                add(Wave::Rumble, 140.0, 55.0, 0.35, 0.40);
            }
            AudioCue::Earthquake => {
                add(Wave::Rumble, 68.0, 38.0, 0.55, 1.05);
            }
            AudioCue::IronRain => {
                add(Wave::Noise, 1200.0, 260.0, 0.38, 0.65);
                add(Wave::Bell, 310.0, 180.0, 0.25, 0.50);
            }
            AudioCue::RiotMisfire => {
                add(Wave::Horn, 185.0, 155.0, 0.36, 0.32);
                add(Wave::Horn, 196.0, 145.0, 0.30, 0.32);
            }
            AudioCue::GreaterEventStart => {
                add(Wave::Horn, 110.0, 108.0, 0.46, 1.35);
                add(Wave::Horn, 164.81, 162.0, 0.30, 1.20);
            }
            AudioCue::GreaterEventWin | AudioCue::ObjectiveComplete => {
                add(Wave::Bell, 440.0, 440.0, 0.28, 0.75);
                add(Wave::Bell, 554.37, 554.37, 0.24, 0.85);
                add(Wave::Bell, 659.25, 659.25, 0.22, 0.95);
            }
        }
    }
}
