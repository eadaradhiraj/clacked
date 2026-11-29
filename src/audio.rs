use web_sys::{AudioContext, BiquadFilterType, OscillatorType};

use crate::types::SoundEvent;

pub struct AudioEngine {
    ctx: Option<AudioContext>,
    pub muted: bool,
}

impl AudioEngine {
    pub fn new() -> Self {
        Self {
            ctx: None,
            muted: false,
        }
    }

    pub fn unlock(&mut self) {
        if self.ctx.is_none() {
            if let Ok(ctx) = AudioContext::new() {
                let _ = ctx.resume();
                self.ctx = Some(ctx);
            }
        } else if let Some(ctx) = &self.ctx {
            let _ = ctx.resume();
        }
    }

    pub fn play(&mut self, event: SoundEvent) {
        if self.muted {
            return;
        }
        let Some(ctx) = &self.ctx else {
            return;
        };
        let now = ctx.current_time();
        match event {
            SoundEvent::Punch => self.tone(ctx, now, OscillatorType::Triangle, 210.0, 75.0, 0.09, 0.18),
            SoundEvent::MalletHit => {
                self.tone(ctx, now, OscillatorType::Sawtooth, 170.0, 48.0, 0.16, 0.24);
                self.tone(ctx, now, OscillatorType::Square, 420.0, 120.0, 0.08, 0.10);
            }
            SoundEvent::ZapHit => {
                self.tone(ctx, now, OscillatorType::Sawtooth, 680.0, 260.0, 0.11, 0.14);
            }
            SoundEvent::Jump => {
                self.tone(ctx, now, OscillatorType::Sine, 240.0, 540.0, 0.12, 0.14);
            }
            SoundEvent::Bounce => {
                self.tone(ctx, now, OscillatorType::Sine, 180.0, 720.0, 0.20, 0.20);
            }
            SoundEvent::Dash => {
                self.tone(ctx, now, OscillatorType::Triangle, 380.0, 150.0, 0.12, 0.13);
            }
            SoundEvent::StarPickup => {
                self.tone(ctx, now, OscillatorType::Sine, 660.0, 880.0, 0.08, 0.14);
                self.tone(ctx, now + 0.06, OscillatorType::Sine, 990.0, 1320.0, 0.10, 0.14);
            }
            SoundEvent::MegaStarPickup => {
                for (i, freq) in [523.25, 659.25, 783.99, 1046.5].iter().enumerate() {
                    let t = now + i as f64 * 0.055;
                    self.tone(ctx, t, OscillatorType::Triangle, *freq, *freq * 1.05, 0.14, 0.16);
                }
            }
            SoundEvent::CratePickup => {
                self.tone(ctx, now, OscillatorType::Square, 440.0, 660.0, 0.08, 0.11);
                self.tone(ctx, now + 0.07, OscillatorType::Square, 660.0, 880.0, 0.10, 0.11);
            }
            SoundEvent::Shoot => {
                self.tone(ctx, now, OscillatorType::Square, 520.0, 210.0, 0.07, 0.10);
            }
            SoundEvent::Explosion => {
                self.filtered_boom(ctx, now, 0.34, 0.28);
            }
            SoundEvent::RingOut => {
                self.tone(ctx, now, OscillatorType::Sawtooth, 520.0, 110.0, 0.42, 0.16);
            }
            SoundEvent::HornBlast => {
                self.tone(ctx, now, OscillatorType::Sawtooth, 310.0, 290.0, 0.24, 0.18);
                self.tone(ctx, now, OscillatorType::Sawtooth, 465.0, 440.0, 0.24, 0.14);
            }
            SoundEvent::BombTick => {
                self.tone(ctx, now, OscillatorType::Square, 980.0, 880.0, 0.04, 0.08);
            }
            SoundEvent::Whistle => {
                self.tone(ctx, now, OscillatorType::Sine, 1250.0, 1480.0, 0.14, 0.14);
                self.tone(ctx, now + 0.15, OscillatorType::Sine, 1480.0, 1650.0, 0.18, 0.14);
            }
            SoundEvent::Victory => {
                let notes = [523.25, 659.25, 783.99, 1046.5, 783.99, 1046.5];
                let durs = [0.11, 0.11, 0.11, 0.22, 0.10, 0.36];
                let mut t = now;
                for (f, d) in notes.iter().zip(durs.iter()) {
                    self.tone(ctx, t, OscillatorType::Triangle, *f, *f, *d, 0.17);
                    t += *d * 0.9;
                }
            }
        }
    }

    fn tone(
        &self,
        ctx: &AudioContext,
        start: f64,
        kind: OscillatorType,
        freq_start: f64,
        freq_end: f64,
        duration: f64,
        volume: f64,
    ) {
        let Ok(osc) = ctx.create_oscillator() else {
            return;
        };
        let Ok(gain) = ctx.create_gain() else {
            return;
        };
        osc.set_type(kind);
        let _ = osc.frequency().set_value_at_time(freq_start as f32, start);
        let _ = osc
            .frequency()
            .exponential_ramp_to_value_at_time(freq_end.max(20.0) as f32, start + duration);
        let _ = gain.gain().set_value_at_time(volume as f32, start);
        let _ = gain
            .gain()
            .exponential_ramp_to_value_at_time(0.001, start + duration);
        let _ = osc.connect_with_audio_node(&gain);
        let _ = gain.connect_with_audio_node(&ctx.destination());
        let _ = osc.start_with_when(start);
        let _ = osc.stop_with_when(start + duration + 0.02);
    }

    fn filtered_boom(&self, ctx: &AudioContext, start: f64, duration: f64, volume: f64) {
        let Ok(osc) = ctx.create_oscillator() else {
            return;
        };
        let Ok(filter) = ctx.create_biquad_filter() else {
            return;
        };
        let Ok(gain) = ctx.create_gain() else {
            return;
        };
        osc.set_type(OscillatorType::Sawtooth);
        let _ = osc.frequency().set_value_at_time(140.0, start);
        let _ = osc
            .frequency()
            .exponential_ramp_to_value_at_time(32.0, start + duration);

        filter.set_type(BiquadFilterType::Lowpass);
        let _ = filter.frequency().set_value_at_time(700.0, start);
        let _ = filter
            .frequency()
            .exponential_ramp_to_value_at_time(110.0, start + duration);

        let _ = gain.gain().set_value_at_time(volume as f32, start);
        let _ = gain
            .gain()
            .exponential_ramp_to_value_at_time(0.001, start + duration);

        let _ = osc.connect_with_audio_node(&filter);
        let _ = filter.connect_with_audio_node(&gain);
        let _ = gain.connect_with_audio_node(&ctx.destination());
        let _ = osc.start_with_when(start);
        let _ = osc.stop_with_when(start + duration + 0.02);
    }
}
