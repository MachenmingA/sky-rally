use std::sync::{Arc, Mutex};

use bevy::prelude::*;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{SampleFormat, Stream, StreamConfig};
use sim_core::sfx::{Mixer, RATE};

pub struct AudioEngine {
    mixer: Arc<Mutex<Mixer>>,
    _stream: Option<Stream>,
    active: bool,
}

impl AudioEngine {
    pub fn new(silent: bool) -> Self {
        let mixer = Arc::new(Mutex::new(Mixer::default()));
        if silent {
            return Self {
                mixer,
                _stream: None,
                active: false,
            };
        }
        let stream = open_stream(Arc::clone(&mixer));
        let active = stream.is_some();
        Self {
            mixer,
            _stream: stream,
            active,
        }
    }

    pub fn trigger(&self, flags: u16) {
        if !self.active || flags == 0 {
            return;
        }
        if let Ok(mut m) = self.mixer.lock() {
            m.begin(flags);
        }
    }
}

struct Resampler {
    mixer: Arc<Mutex<Mixer>>,
    buf: Vec<i16>,
    pos: usize,
    phase: f64,
    prev: f32,
    curr: f32,
    step: f64,
}

impl Resampler {
    fn new(mixer: Arc<Mutex<Mixer>>, out_rate: u32) -> Self {
        Self {
            mixer,
            buf: vec![0i16; 360],
            pos: 360,
            phase: 1.0,
            prev: 0.0,
            curr: 0.0,
            step: RATE as f64 / out_rate.max(8000) as f64,
        }
    }

    fn next_mono(&mut self) -> f32 {
        self.phase += self.step;
        while self.phase >= 1.0 {
            self.phase -= 1.0;
            self.prev = self.curr;
            if self.pos >= self.buf.len() {
                self.buf.fill(0);
                if let Ok(mut m) = self.mixer.lock() {
                    if m.alive() {
                        m.fill(&mut self.buf);
                    }
                }
                self.pos = 0;
            }
            self.curr = self.buf[self.pos] as f32 / 32768.0;
            self.pos += 1;
        }
        let t = self.phase as f32;
        (self.prev + (self.curr - self.prev) * t).clamp(-0.98, 0.98)
    }
}

fn open_stream(mixer: Arc<Mutex<Mixer>>) -> Option<Stream> {
    let host = cpal::default_host();
    let device = host.default_output_device()?;
    let supported = device.default_output_config().ok()?;
    let channels = supported.channels() as usize;
    let sample_rate = supported.sample_rate();
    let format = supported.sample_format();
    let config: StreamConfig = supported.into();
    let err_fn = |err| {
        warn!("audio stream error: {err}");
    };
    let stream = match format {
        SampleFormat::F32 => {
            let mut rs = Resampler::new(mixer, sample_rate);
            device.build_output_stream(
                &config,
                move |data: &mut [f32], _| {
                    for frame in data.chunks_mut(channels.max(1)) {
                        let s = rs.next_mono();
                        for ch in frame {
                            *ch = s;
                        }
                    }
                },
                err_fn,
                None,
            )
        }
        SampleFormat::I16 => {
            let mut rs = Resampler::new(mixer, sample_rate);
            device.build_output_stream(
                &config,
                move |data: &mut [i16], _| {
                    for frame in data.chunks_mut(channels.max(1)) {
                        let s = (rs.next_mono() * 32767.0) as i16;
                        for ch in frame {
                            *ch = s;
                        }
                    }
                },
                err_fn,
                None,
            )
        }
        SampleFormat::U16 => {
            let mut rs = Resampler::new(mixer, sample_rate);
            device.build_output_stream(
                &config,
                move |data: &mut [u16], _| {
                    for frame in data.chunks_mut(channels.max(1)) {
                        let s = ((rs.next_mono() * 0.5 + 0.5) * 65535.0) as u16;
                        for ch in frame {
                            *ch = s;
                        }
                    }
                },
                err_fn,
                None,
            )
        }
        _ => return None,
    }
    .ok()?;
    stream.play().ok()?;
    Some(stream)
}
