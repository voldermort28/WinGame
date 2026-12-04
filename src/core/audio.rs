use rodio::buffer::SamplesBuffer;
use rodio::{OutputStream, Sink};
use std::f32::consts::PI;
use std::sync::mpsc::{self, Sender};
use std::thread;

#[derive(Debug, Clone, Copy)]
pub enum SoundEffect {
    UiClick,
    TileReveal,
    FlagToggle,
    MineExplode,
    CardFlip,
    CardPlace,
    CardSweep,
    Victory,
}

#[derive(Debug, Clone)]
pub struct AudioEngine {
    tx: Option<Sender<SoundEffect>>,
}

impl AudioEngine {
    pub fn new() -> Self {
        let (tx, rx) = mpsc::channel::<SoundEffect>();
        let spawn_result = thread::Builder::new()
            .name("wingame-audio".into())
            .spawn(move || {
                let Ok((_stream, handle)) = OutputStream::try_default() else {
                    return;
                };
                while let Ok(effect) = rx.recv() {
                    let samples = synthesize(effect);
                    if let Ok(sink) = Sink::try_new(&handle) {
                        sink.append(SamplesBuffer::new(1, 44_100, samples));
                        sink.detach();
                    }
                }
            });

        Self {
            tx: spawn_result.ok().map(|_| tx),
        }
    }

    pub fn play(&self, effect: SoundEffect, enabled: bool) {
        if !enabled {
            return;
        }
        if let Some(tx) = &self.tx {
            let _ = tx.send(effect);
        }
    }
}

impl Default for AudioEngine {
    fn default() -> Self {
        Self::new()
    }
}

fn synthesize(effect: SoundEffect) -> Vec<f32> {
    const SR: f32 = 44_100.0;
    match effect {
        SoundEffect::UiClick => tone_burst(SR, 760.0, 920.0, 0.028, 0.08),
        SoundEffect::TileReveal => tone_burst(SR, 520.0, 660.0, 0.04, 0.09),
        SoundEffect::FlagToggle => tone_burst(SR, 880.0, 620.0, 0.045, 0.09),
        SoundEffect::CardFlip => soft_card_snap(SR, 0.045, 0.11, 1400.0),
        SoundEffect::CardPlace => soft_card_snap(SR, 0.05, 0.12, 900.0),
        SoundEffect::CardSweep => {
            let mut out = tone_burst(SR, 523.25, 659.25, 0.08, 0.10);
            out.extend(tone_burst(SR, 659.25, 783.99, 0.09, 0.10));
            out
        }
        SoundEffect::MineExplode => {
            let len = (SR * 0.28) as usize;
            let mut lcg: u32 = 0x1234_5678;
            (0..len)
                .map(|i| {
                    let t = i as f32 / SR;
                    let env = (1.0 - t / 0.28).powi(2);
                    lcg = lcg.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                    let noise = ((lcg >> 16) as f32 / 32_768.0) - 1.0;
                    let low = (2.0 * PI * (110.0 - 70.0 * (t / 0.28)) * t).sin();
                    (noise * 0.45 + low * 0.55) * env * 0.22
                })
                .collect()
        }
        SoundEffect::Victory => {
            // Pleasant Windows 11-inspired major-9th chime
            let notes = [
                (523.25, 0.11),
                (659.25, 0.11),
                (783.99, 0.11),
                (1046.50, 0.26),
            ];
            let mut out = Vec::new();
            for (freq, dur) in notes {
                out.extend(bell_note(SR, freq, dur, 0.13));
            }
            out
        }
    }
}

fn tone_burst(sr: f32, start_hz: f32, end_hz: f32, duration: f32, gain: f32) -> Vec<f32> {
    let len = (sr * duration) as usize;
    let mut phase = 0.0f32;
    (0..len)
        .map(|i| {
            let progress = i as f32 / len as f32;
            let freq = start_hz + (end_hz - start_hz) * progress;
            phase += 2.0 * PI * freq / sr;
            let attack = (progress * 12.0).min(1.0);
            let decay = (1.0 - progress).powf(1.5);
            phase.sin() * attack * decay * gain
        })
        .collect()
}

fn soft_card_snap(sr: f32, duration: f32, gain: f32, pitch: f32) -> Vec<f32> {
    let len = (sr * duration) as usize;
    let mut lcg: u32 = 0x9E37_79B9;
    (0..len)
        .map(|i| {
            let t = i as f32 / sr;
            let progress = i as f32 / len as f32;
            let env = (progress * 15.0).min(1.0) * (1.0 - progress).powi(2);
            lcg = lcg.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let noise = ((lcg >> 16) as f32 / 32_768.0) - 1.0;
            let click = (2.0 * PI * pitch * t).sin();
            (noise * 0.4 + click * 0.6) * env * gain
        })
        .collect()
}

fn bell_note(sr: f32, freq: f32, duration: f32, gain: f32) -> Vec<f32> {
    let len = (sr * duration) as usize;
    (0..len)
        .map(|i| {
            let t = i as f32 / sr;
            let progress = i as f32 / len as f32;
            let env = (progress * 20.0).min(1.0) * (1.0 - progress).powf(1.6);
            let fundamental = (2.0 * PI * freq * t).sin();
            let overtone = (2.0 * PI * freq * 2.0 * t).sin() * 0.28;
            (fundamental + overtone) * env * gain
        })
        .collect()
}
