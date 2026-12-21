//! Bounded, transient PCM ingestion. Activity is evidence about energy, NOT a transcript.
//! Clock positions count per-channel source samples; transport gaps never become silence.
//! No capture, retained recording, resampling, or implicit permission is performed here.
use std::mem;

#[derive(Clone, Debug)]
pub struct InputConfig {
    pub sample_rate: u32,
    pub channels: u16,
    pub frame_ms: u16,
    pub start_frames: usize,
    pub end_silence_frames: usize,
    pub minimum_rms: f32,
    pub maximum_utterance_frames: usize,
    /// Number of interleaved scalar samples admitted by one call.
    pub maximum_chunk_samples: usize,
}
impl Default for InputConfig {
    fn default() -> Self {
        Self { sample_rate: 16_000, channels: 1, frame_ms: 20, start_frames: 3,
            end_silence_frames: 15, minimum_rms: 0.015, maximum_utterance_frames: 1500,
            maximum_chunk_samples: 192_000 }
    }
}
impl InputConfig {
    fn frame_samples(&self) -> Result<usize, String> {
        if !(8_000..=96_000).contains(&self.sample_rate) || !(1..=2).contains(&self.channels)
            || ![10,20,30].contains(&self.frame_ms)
            || (self.sample_rate as u64 * self.frame_ms as u64) % 1000 != 0 {
            return Err("E_AUDIO_FORMAT: 8–96 kHz mono/stereo and integral 10/20/30 ms frames required".into());
        }
        if self.start_frames == 0 || self.start_frames > 100 || self.end_silence_frames == 0
            || self.end_silence_frames > 1000 || self.maximum_utterance_frames < self.start_frames
            || self.maximum_utterance_frames > 180_000 || !self.minimum_rms.is_finite()
            || self.minimum_rms <= 0.0 || self.minimum_rms >= 1.0
            || self.maximum_chunk_samples == 0 || self.maximum_chunk_samples > 1_920_000 {
            return Err("E_AUDIO_LIMIT: invalid framing/activity resource bounds".into());
        }
        Ok(self.sample_rate as usize * self.frame_ms as usize / 1000)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct AudioFrame {
    pub start_sample: u64,
    pub end_sample: u64,
    /// Fixed-scale downmixed PCM, NOT per-frame peak-normalized noise.
    pub samples: Vec<f32>,
    /// RMS after DC removal, which prevents constant input from becoming activity.
    pub rms: f32,
    pub peak: f32,
    pub zero_crossing_rate: f32,
    pub clipped_samples: u32,
    pub complete: bool,
    pub candidate_activity: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EndpointReason { Silence, Limit, Gap, Complete, Truncated, Cancelled }
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EndpointEvent {
    Started { start_sample: u64 },
    Ended { start_sample: u64, end_sample: u64, reason: EndpointReason },
    Gap { expected_sample: u64, actual_sample: u64, discarded_samples: u64 },
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct InputBatch { pub frames: Vec<AudioFrame>, pub events: Vec<EndpointEvent> }
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct InputStats {
    pub expected_source_sample: u64,
    pub accepted_source_samples: u64,
    pub missing_source_samples: u64,
    pub emitted_frames: u64,
    pub discarded_samples: u64,
    pub activity_segments: u64,
    pub finished: bool,
    pub cancelled: bool,
}

/// One object belongs to one admitted microphone/recorded-stream generation.
/// The host owns the permission and generation checks; create a NEW object on restart.
pub struct PcmStream {
    config: InputConfig,
    frame_samples: usize,
    pending: Vec<f32>,
    pending_clipping: Vec<bool>,
    pending_start: u64,
    stats: InputStats,
    candidate_start: u64,
    candidate_count: usize,
    active_start: Option<u64>,
    active_frames: usize,
    quiet_frames: usize,
    last_active_end: u64,
}
impl PcmStream {
    pub fn new(config: InputConfig) -> Result<Self, String> {
        let frame_samples = config.frame_samples()?;
        Ok(Self { config, frame_samples, pending: Vec::with_capacity(frame_samples),
            pending_clipping: Vec::with_capacity(frame_samples), pending_start: 0,
            stats: InputStats::default(), candidate_start: 0, candidate_count: 0,
            active_start: None, active_frames: 0, quiet_frames: 0, last_active_end: 0 })
    }
    pub fn config(&self) -> &InputConfig { &self.config }
    pub fn stats(&self) -> InputStats { self.stats.clone() }
    pub fn pending_samples(&self) -> usize { self.pending.len() }
    /// A separately observed transport/filter discontinuity may arrive before
    /// the next supported output sample. Retire the current activity now, not
    /// later at EOF, and never materialize the missing interval as silence.
    pub fn discontinuity(&mut self, next_sample: u64) -> Result<InputBatch, String> {
        self.check(self.stats.expected_source_sample, 0)?;
        if next_sample < self.stats.expected_source_sample {
            return Err("E_AUDIO_CLOCK: discontinuity cannot move source time backwards".into());
        }
        let mut batch = InputBatch::default();
        if next_sample > self.stats.expected_source_sample {
            self.end(EndpointReason::Gap, &mut batch.events);
            batch.events.push(EndpointEvent::Gap { expected_sample:self.stats.expected_source_sample,
                actual_sample:next_sample, discarded_samples:self.pending.len() as u64 });
            self.stats.missing_source_samples += next_sample-self.stats.expected_source_sample;
            self.discard_pending();self.reset_activity();self.stats.expected_source_sample=next_sample;
        }
        Ok(batch)
    }
    fn check(&self, first_sample: u64, length: usize) -> Result<u64, String> {
        if self.stats.cancelled { return Err("E_CANCELLED: PCM stream retired".into()); }
        if self.stats.finished { return Err("E_AUDIO_CLOSED: PCM stream already finished".into()); }
        if length > self.config.maximum_chunk_samples || length % self.config.channels as usize != 0 {
            return Err("E_AUDIO_FRAME: chunk exceeds bound or splits an interleaved channel frame".into());
        }
        if first_sample < self.stats.expected_source_sample || (length == 0 && first_sample != self.stats.expected_source_sample) {
            return Err("E_AUDIO_CLOCK: duplicate, reordered, or empty discontinuous chunk".into());
        }
        first_sample.checked_add((length / self.config.channels as usize) as u64)
            .ok_or_else(|| "E_AUDIO_CLOCK: source position overflow".into())
    }
    pub fn push_i16(&mut self, first_sample: u64, interleaved: &[i16]) -> Result<InputBatch, String> {
        let next = self.check(first_sample, interleaved.len())?;
        let channels = self.config.channels as usize;
        let samples = interleaved.chunks_exact(channels).map(|values| {
            let sum: f32 = values.iter().map(|value| *value as f32 / 32768.0).sum();
            (sum / channels as f32, values.iter().any(|value| *value == i16::MIN || *value == i16::MAX))
        });
        Ok(self.admit(first_sample, next, samples))
    }
    pub fn push_f32(&mut self, first_sample: u64, interleaved: &[f32]) -> Result<InputBatch, String> {
        let next = self.check(first_sample, interleaved.len())?;
        // Preflight the entire chunk. An invalid suffix cannot partially advance the stream.
        if interleaved.iter().any(|value| !value.is_finite() || !(-1.0..=1.0).contains(value)) {
            return Err("E_AUDIO_SAMPLE: finite normalized PCM in [-1,1] required".into());
        }
        let channels = self.config.channels as usize;
        let samples = interleaved.chunks_exact(channels).map(|values| {
            (values.iter().sum::<f32>() / channels as f32, values.iter().any(|value| value.abs() >= 1.0))
        });
        Ok(self.admit(first_sample, next, samples))
    }
    fn admit(&mut self, first_sample: u64, next: u64, samples: impl Iterator<Item=(f32,bool)>) -> InputBatch {
        let mut batch = InputBatch::default();
        if first_sample > self.stats.expected_source_sample {
            self.end(EndpointReason::Gap, &mut batch.events);
            let discarded = self.pending.len() as u64;
            batch.events.push(EndpointEvent::Gap { expected_sample: self.stats.expected_source_sample,
                actual_sample: first_sample, discarded_samples: discarded });
            self.stats.missing_source_samples += first_sample - self.stats.expected_source_sample;
            self.discard_pending();
            self.reset_activity();
        }
        self.stats.accepted_source_samples += next - first_sample;
        self.stats.expected_source_sample = next;
        let mut position = first_sample;
        for (sample, clipped) in samples {
            if self.pending.is_empty() { self.pending_start = position; }
            self.pending.push(sample);
            self.pending_clipping.push(clipped);
            position += 1;
            if self.pending.len() == self.frame_samples {
                let frame = self.frame(true);
                self.observe(&frame, &mut batch.events);
                batch.frames.push(frame);
            }
        }
        batch
    }
    fn frame(&mut self, complete: bool) -> AudioFrame {
        let samples = mem::replace(&mut self.pending, Vec::with_capacity(self.frame_samples));
        let count = samples.len();
        let mean = samples.iter().map(|x| *x as f64).sum::<f64>() / count as f64;
        let power = samples.iter().map(|x| (*x as f64 - mean).powi(2)).sum::<f64>() / count as f64;
        let rms = power.sqrt() as f32;
        let peak = samples.iter().map(|x| x.abs()).fold(0.0, f32::max);
        let crossings = samples.windows(2).filter(|pair| (pair[0] as f64 - mean).is_sign_positive()
            != (pair[1] as f64 - mean).is_sign_positive()).count();
        let clipped_samples = self.pending_clipping.iter().filter(|x| **x).count() as u32;
        self.pending_clipping.clear();
        self.stats.emitted_frames += 1;
        AudioFrame { start_sample: self.pending_start, end_sample: self.pending_start + count as u64,
            samples, rms, peak, zero_crossing_rate: crossings as f32 / count.saturating_sub(1).max(1) as f32,
            clipped_samples, complete, candidate_activity: complete && rms >= self.config.minimum_rms }
    }
    fn observe(&mut self, frame: &AudioFrame, events: &mut Vec<EndpointEvent>) {
        // A truncated tail cannot satisfy an onset frame or invent a final sound.
        if !frame.complete { return; }
        if frame.candidate_activity {
            self.quiet_frames = 0;
            self.last_active_end = frame.end_sample;
            if self.active_start.is_none() {
                if self.candidate_count == 0 { self.candidate_start = frame.start_sample; }
                self.candidate_count += 1;
                if self.candidate_count >= self.config.start_frames {
                    self.active_start = Some(self.candidate_start);
                    self.active_frames = self.candidate_count;
                    self.stats.activity_segments += 1;
                    events.push(EndpointEvent::Started { start_sample: self.candidate_start });
                }
            } else { self.active_frames += 1; }
        } else {
            self.candidate_count = 0;
            if self.active_start.is_some() {
                self.quiet_frames += 1;
                self.active_frames += 1;
                if self.quiet_frames >= self.config.end_silence_frames {
                    self.end(EndpointReason::Silence, events);
                }
            }
        }
        if self.active_start.is_some() && self.active_frames >= self.config.maximum_utterance_frames {
            self.end(EndpointReason::Limit, events);
        }
    }
    fn end(&mut self, reason: EndpointReason, events: &mut Vec<EndpointEvent>) {
        if let Some(start_sample) = self.active_start.take() {
            events.push(EndpointEvent::Ended { start_sample, end_sample: self.last_active_end, reason });
        }
        self.reset_activity();
    }
    fn reset_activity(&mut self) {
        self.active_start = None;
        self.active_frames = 0;
        self.quiet_frames = 0;
        self.candidate_count = 0;
    }
    fn discard_pending(&mut self) {
        self.stats.discarded_samples += self.pending.len() as u64;
        // Clear original PCM as well as lengths; no audio survives retirement in this object.
        self.pending.fill(0.0);
        self.pending.clear();
        self.pending_clipping.clear();
    }
    pub fn finish(&mut self, truncated: bool) -> Result<InputBatch, String> {
        self.check(self.stats.expected_source_sample, 0)?;
        let mut batch = InputBatch::default();
        if !self.pending.is_empty() { batch.frames.push(self.frame(false)); }
        self.end(if truncated { EndpointReason::Truncated } else { EndpointReason::Complete }, &mut batch.events);
        self.stats.finished = true;
        Ok(batch)
    }
    /// Idempotent cancellation never flushes pending PCM or emits a recognition result.
    pub fn cancel(&mut self) -> InputBatch {
        let mut batch = InputBatch::default();
        if !self.stats.cancelled {
            self.end(EndpointReason::Cancelled, &mut batch.events);
            self.discard_pending();
            self.stats.cancelled = true;
            self.stats.finished = true;
        }
        batch
    }
}
impl Drop for PcmStream { fn drop(&mut self) { self.pending.fill(0.0); } }
