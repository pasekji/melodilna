//! The audio device layer (cpal). Only compiled with the `device` feature.
//!
//! Everything that makes sound is rendered by `melodilna_core` into mono `f32`
//! buffers. This module only moves those samples to and from the hardware.
//! The callbacks never allocate or lock: scratch buffers are allocated before
//! the stream starts and level measurements go through atomics.

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, Sample, SampleFormat, SizedSample};
use std::fmt;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering};

/// Largest block rendered at once; longer device buffers are split.
const SCRATCH_FRAMES: usize = 8192;

/// Device names tried in order on Linux before the host default. When a sound
/// server runs, the raw ALSA default device is often busy.
#[cfg(target_os = "linux")]
const PREFERRED_IDS: &[&str] = &["pipewire", "pulse", "default"];
#[cfg(not(target_os = "linux"))]
const PREFERRED_IDS: &[&str] = &[];

/// A failure when opening an audio device, with a Czech explanation.
#[derive(Debug, Clone, PartialEq)]
pub enum AudioError {
    /// No device of the requested direction exists.
    NoDevice { input: bool },
    /// The device exists but another program holds it.
    Busy { device: String },
    /// The operating system refused access (typically the microphone on macOS).
    Permission { device: String },
    /// The device does not offer a sample format we can use.
    Unsupported { device: String, detail: String },
    /// Anything else.
    Other { device: String, detail: String },
}

impl fmt::Display for AudioError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AudioError::NoDevice { input: false } => f.write_str(tr!(
                "Nenašel jsem žádné zvukové zařízení pro přehrávání. Zkontroluj, že je připojené \
                 a že ho systém vidí (Linux: aplay -l, macOS: Nastavení systému → Zvuk).",
                "No playback device found. Check that it is connected and that the system \
                 sees it (Linux: aplay -l, macOS: System Settings → Sound)."
            )),
            AudioError::NoDevice { input: true } => f.write_str(tr!(
                "Nenašel jsem žádný mikrofon. Připoj ho nebo ho zapni v nastavení zvuku systému.",
                "No microphone found. Connect one or turn it on in the system sound settings."
            )),
            AudioError::Busy { device } => f.write_str(&trf!(
                "Zařízení {device} je obsazené jiným programem. Zavři program, který zvuk drží, \
                 nebo v mistni.toml nastav jiné zařízení (seznam ukáže melo zvuk).",
                "Device {device} is used by another program. Close the program holding the \
                 sound, or set another device in mistni.toml (melo zvuk shows the list)."
            )),
            AudioError::Permission { device } => f.write_str(&trf!(
                "Systém nepustil Melodílnu k zařízení {device}. {}",
                "The system didn't let Melodílna use {device}. {}",
                permission_hint()
            )),
            AudioError::Unsupported { device, detail } => f.write_str(&trf!(
                "Zařízení {device} nenabízí formát zvuku, se kterým umím pracovat ({detail}). \
                 Zkus v mistni.toml nastavit jiné zařízení.",
                "Device {device} offers no sound format I can work with ({detail}). \
                 Try another device in mistni.toml."
            )),
            AudioError::Other { device, detail } => f.write_str(&trf!(
                "Zařízení {device} nejde otevřít: {detail}. Zkus v mistni.toml nastavit jiné zařízení.",
                "Device {device} can't be opened: {detail}. Try another device in mistni.toml."
            )),
        }
    }
}

impl std::error::Error for AudioError {}

/// Where to allow microphone access on this system.
pub fn permission_hint() -> &'static str {
    if cfg!(target_os = "macos") {
        tr!(
            "Povol terminálu mikrofon: Nastavení systému → Soukromí a zabezpečení → Mikrofon, \
             zapni tam svůj terminál a spusť ho znovu.",
            "Allow the microphone for your terminal: System Settings → Privacy & Security → \
             Microphone, turn your terminal on there and start it again."
        )
    } else {
        tr!(
            "Zkontroluj, že tvůj uživatel smí používat zvuk (skupina audio) a že vstup není \
             ztlumený (pavucontrol nebo alsamixer).",
            "Check that your user may use sound (the audio group) and that the input is not \
             muted (pavucontrol or alsamixer)."
        )
    }
}

/// One device as shown to the user.
#[derive(Debug, Clone)]
pub struct DeviceInfo {
    /// Stable identifier, used in `mistni.toml`.
    pub id: String,
    /// Human readable name.
    pub name: String,
}

/// Devices found on the default host.
#[derive(Debug, Clone)]
pub struct DeviceList {
    pub host: String,
    pub outputs: Vec<DeviceInfo>,
    pub inputs: Vec<DeviceInfo>,
}

fn device_id(device: &cpal::Device) -> String {
    device
        .id()
        .map(|id| id.id().to_string())
        .unwrap_or_else(|_| device.to_string())
}

fn device_name(device: &cpal::Device) -> String {
    device
        .description()
        .map(|d| d.name().to_string())
        .unwrap_or_else(|_| device.to_string())
}

fn info(device: &cpal::Device) -> DeviceInfo {
    DeviceInfo {
        id: device_id(device),
        name: device_name(device),
    }
}

/// Lists output and input devices of the default host.
pub fn list_devices() -> DeviceList {
    let host = cpal::default_host();
    let outputs = host
        .output_devices()
        .map(|devs| devs.map(|d| info(&d)).collect())
        .unwrap_or_default();
    let inputs = host
        .input_devices()
        .map(|devs| devs.map(|d| info(&d)).collect())
        .unwrap_or_default();
    DeviceList {
        host: host.id().name().to_string(),
        outputs,
        inputs,
    }
}

/// Does `device` match a user supplied name (`pipewire`, `alsa:pipewire` or the long name)?
fn matches(device: &cpal::Device, wanted: &str) -> bool {
    let full = device.id().map(|id| id.to_string()).unwrap_or_default();
    device_id(device) == wanted || full == wanted || device_name(device) == wanted
}

/// Devices to try, best first: the configured one, the preferred Linux
/// devices and finally the host default.
fn candidates(input: bool, configured: Option<&str>) -> Vec<cpal::Device> {
    let host = cpal::default_host();
    let all: Vec<cpal::Device> = if input {
        host.input_devices()
            .map(|d| d.collect())
            .unwrap_or_default()
    } else {
        host.output_devices()
            .map(|d| d.collect())
            .unwrap_or_default()
    };
    let mut result: Vec<cpal::Device> = Vec::new();
    let mut push = |device: cpal::Device| {
        if !result.contains(&device) {
            result.push(device);
        }
    };
    if let Some(wanted) = configured
        && let Some(d) = all.iter().find(|d| matches(d, wanted))
    {
        push(d.clone());
    }
    for wanted in PREFERRED_IDS {
        if let Some(d) = all.iter().find(|d| device_id(d) == *wanted) {
            push(d.clone());
        }
    }
    let default = if input {
        host.default_input_device()
    } else {
        host.default_output_device()
    };
    if let Some(d) = default {
        push(d);
    }
    result
}

fn map_error(device: &cpal::Device, err: cpal::Error) -> AudioError {
    let device = device_name(device);
    let detail = err.to_string().trim_end_matches('.').to_string();
    match err.kind() {
        cpal::ErrorKind::DeviceNotAvailable | cpal::ErrorKind::HostUnavailable => {
            AudioError::NoDevice { input: false }
        }
        cpal::ErrorKind::DeviceBusy => AudioError::Busy { device },
        cpal::ErrorKind::PermissionDenied => AudioError::Permission { device },
        cpal::ErrorKind::UnsupportedConfig => AudioError::Unsupported { device, detail },
        _ if detail.contains("busy") => AudioError::Busy { device },
        _ => AudioError::Other { device, detail },
    }
}

/// Picks the most useful error to show when every candidate failed.
fn pick_error(errors: Vec<AudioError>, input: bool) -> AudioError {
    let rank = |e: &AudioError| match e {
        AudioError::Permission { .. } => 0,
        AudioError::Busy { .. } => 1,
        AudioError::Unsupported { .. } => 2,
        AudioError::Other { .. } => 3,
        AudioError::NoDevice { .. } => 4,
    };
    errors
        .into_iter()
        .min_by_key(rank)
        .unwrap_or(AudioError::NoDevice { input })
}

/// A running output stream. Dropping it stops the sound.
pub struct Output {
    _stream: cpal::Stream,
    pub sample_rate: u32,
    pub device_name: String,
}

/// The stream configuration with a fixed block size in frames, kept within
/// what the device allows. Without a wish the device decides.
fn with_block(supported: &cpal::SupportedStreamConfig, block: Option<u32>) -> cpal::StreamConfig {
    let mut config: cpal::StreamConfig = (*supported).into();
    if let Some(frames) = block {
        let frames = match supported.buffer_size() {
            cpal::SupportedBufferSize::Range { min, max } => frames.clamp(*min, *max),
            cpal::SupportedBufferSize::Unknown => frames,
        };
        config.buffer_size = cpal::BufferSize::Fixed(frames);
    }
    config
}

/// Opens an output stream on the best available device. `block` asks for
/// a fixed block size in frames (smaller blocks: less delay for the pedal,
/// more work); when the device refuses it, its own size is used.
///
/// `make_render` is called with the device sample rate and returns the render
/// function. The render function fills a mono buffer and runs on the audio
/// thread, so it must not allocate, lock or block.
pub fn open_output<M, R>(
    configured: Option<&str>,
    block: Option<u32>,
    mut make_render: M,
) -> Result<Output, AudioError>
where
    M: FnMut(u32) -> R,
    R: FnMut(&mut [f32]) + Send + 'static,
{
    let devices = candidates(false, configured);
    if devices.is_empty() {
        return Err(AudioError::NoDevice { input: false });
    }
    let mut errors = Vec::new();
    for device in devices {
        let mut result = try_output(&device, &mut make_render, block);
        if result.is_err() && block.is_some() {
            result = try_output(&device, &mut make_render, None);
        }
        match result {
            Ok(output) => return Ok(output),
            Err(e) => errors.push(e),
        }
    }
    Err(pick_error(errors, false))
}

fn try_output<M, R>(
    device: &cpal::Device,
    make_render: &mut M,
    block: Option<u32>,
) -> Result<Output, AudioError>
where
    M: FnMut(u32) -> R,
    R: FnMut(&mut [f32]) + Send + 'static,
{
    let supported = device
        .default_output_config()
        .map_err(|e| map_error(device, e))?;
    let format = supported.sample_format();
    let config = with_block(&supported, block);
    let render = make_render(config.sample_rate);
    let stream = match format {
        SampleFormat::F32 => build_output::<f32, R>(device, config, render),
        SampleFormat::F64 => build_output::<f64, R>(device, config, render),
        SampleFormat::I16 => build_output::<i16, R>(device, config, render),
        SampleFormat::I32 => build_output::<i32, R>(device, config, render),
        SampleFormat::U16 => build_output::<u16, R>(device, config, render),
        SampleFormat::U8 => build_output::<u8, R>(device, config, render),
        SampleFormat::I8 => build_output::<i8, R>(device, config, render),
        other => {
            return Err(AudioError::Unsupported {
                device: device_name(device),
                detail: format!("{other}"),
            });
        }
    }
    .map_err(|e| map_error(device, e))?;
    stream.play().map_err(|e| map_error(device, e))?;
    Ok(Output {
        _stream: stream,
        sample_rate: config.sample_rate,
        device_name: device_name(device),
    })
}

fn build_output<T, R>(
    device: &cpal::Device,
    config: cpal::StreamConfig,
    mut render: R,
) -> Result<cpal::Stream, cpal::Error>
where
    T: SizedSample + FromSample<f32>,
    R: FnMut(&mut [f32]) + Send + 'static,
{
    let channels = config.channels.max(1) as usize;
    // Allocated here, before the stream starts, and reused in every callback.
    let mut scratch = vec![0.0_f32; SCRATCH_FRAMES];
    device.build_output_stream(
        config,
        move |data: &mut [T], _info: &cpal::OutputCallbackInfo| {
            for chunk in data.chunks_mut(SCRATCH_FRAMES * channels) {
                let frames = chunk.len() / channels;
                let mono = &mut scratch[..frames];
                mono.fill(0.0);
                render(mono);
                for (frame, &value) in chunk.chunks_mut(channels).zip(mono.iter()) {
                    for out in frame {
                        *out = T::from_sample(value);
                    }
                }
            }
        },
        // Stream errors (underruns) are not fatal; there is nowhere to show them
        // from the audio thread without allocating.
        |_err| {},
        None,
    )
}

/// Channels whose peak level is measured separately (enough for any
/// sound card with a few inputs).
pub const METERED_CHANNELS: usize = 8;

/// A running input stream that tracks the peak level of every channel and,
/// when asked, hands the samples of the microphone channel over through a
/// ring buffer. Dropping it stops recording.
pub struct LevelMeter {
    _stream: cpal::Stream,
    channel_peaks: Arc<[AtomicU32; METERED_CHANNELS]>,
    frames: Arc<AtomicUsize>,
    samples: Option<rtrb::Consumer<f32>>,
    pub sample_rate: u32,
    pub device_name: String,
    /// Channels the device delivers.
    pub channels: usize,
    /// The channel used as the microphone (from 0).
    pub channel: usize,
    /// The configured channel does not exist on the device, so the first one is used.
    pub channel_missing: bool,
}

impl LevelMeter {
    /// Highest absolute sample value of the microphone channel so far.
    pub fn peak(&self) -> f32 {
        self.channel_peak(self.channel)
    }

    /// Highest absolute sample value of one channel so far (0 for channels
    /// that are not measured).
    pub fn channel_peak(&self, channel: usize) -> f32 {
        self.channel_peaks
            .get(channel)
            .map_or(0.0, |bits| f32::from_bits(bits.load(Ordering::Relaxed)))
    }

    /// Peaks of all measured channels, in order.
    pub fn channel_peaks(&self) -> Vec<f32> {
        (0..self.channels.min(METERED_CHANNELS))
            .map(|c| self.channel_peak(c))
            .collect()
    }

    /// The loudest value of the microphone channel since the last call
    /// (for a live meter).
    pub fn take_peak(&self) -> f32 {
        self.channel_peaks
            .get(self.channel)
            .map_or(0.0, |bits| f32::from_bits(bits.swap(0, Ordering::Relaxed)))
    }

    /// Hands the microphone samples over to someone else (the engine).
    pub fn take_samples(&mut self) -> Option<rtrb::Consumer<f32>> {
        self.samples.take()
    }

    /// Number of frames received so far.
    pub fn frames(&self) -> usize {
        self.frames.load(Ordering::Relaxed)
    }

    /// Moves every sample received so far into `out` (capture streams only).
    pub fn drain_into(&mut self, out: &mut Vec<f32>) {
        if let Some(samples) = &mut self.samples {
            while let Ok(sample) = samples.pop() {
                out.push(sample);
            }
        }
    }
}

/// Seconds of microphone samples the ring buffer holds.
const CAPTURE_SECONDS: usize = 4;

/// Opens the microphone and measures its peak level. `channel` is the
/// microphone channel (from 0).
pub fn open_level_meter(
    configured: Option<&str>,
    channel: usize,
) -> Result<LevelMeter, AudioError> {
    open_input(configured, channel, false, None)
}

/// Opens the microphone and passes the samples of its channel to the
/// program. `block` asks for a fixed block size, as in [`open_output`].
pub fn open_capture(
    configured: Option<&str>,
    channel: usize,
    block: Option<u32>,
) -> Result<LevelMeter, AudioError> {
    open_input(configured, channel, true, block)
}

fn open_input(
    configured: Option<&str>,
    channel: usize,
    capture: bool,
    block: Option<u32>,
) -> Result<LevelMeter, AudioError> {
    let devices = candidates(true, configured);
    if devices.is_empty() {
        return Err(AudioError::NoDevice { input: true });
    }
    let mut errors = Vec::new();
    for device in devices {
        let mut result = try_level_meter(&device, channel, capture, block);
        if result.is_err() && block.is_some() {
            result = try_level_meter(&device, channel, capture, None);
        }
        match result {
            Ok(meter) => return Ok(meter),
            Err(AudioError::NoDevice { .. }) => errors.push(AudioError::NoDevice { input: true }),
            Err(e) => errors.push(e),
        }
    }
    Err(pick_error(errors, true))
}

/// The input configuration to open: the device default, with more channels
/// when the wanted channel lies beyond the default ones and the device
/// offers them at the same rate and format.
fn input_config(
    device: &cpal::Device,
    channel: usize,
) -> Result<cpal::SupportedStreamConfig, AudioError> {
    let default = device
        .default_input_config()
        .map_err(|e| map_error(device, e))?;
    if channel < usize::from(default.channels()) {
        return Ok(default);
    }
    let wider = device.supported_input_configs().ok().and_then(|ranges| {
        ranges
            .filter(|r| {
                usize::from(r.channels()) > channel && r.sample_format() == default.sample_format()
            })
            .min_by_key(|r| r.channels())
            .and_then(|r| r.try_with_sample_rate(default.sample_rate()))
    });
    Ok(wider.unwrap_or(default))
}

fn try_level_meter(
    device: &cpal::Device,
    wanted_channel: usize,
    capture: bool,
    block: Option<u32>,
) -> Result<LevelMeter, AudioError> {
    let supported = input_config(device, wanted_channel)?;
    let format = supported.sample_format();
    let config = with_block(&supported, block);
    let channels = usize::from(config.channels.max(1));
    let channel_missing = wanted_channel >= channels;
    let channel = if channel_missing { 0 } else { wanted_channel };
    let channel_peaks: Arc<[AtomicU32; METERED_CHANNELS]> =
        Arc::new(std::array::from_fn(|_| AtomicU32::new(0)));
    let frames = Arc::new(AtomicUsize::new(0));
    // The ring buffer is allocated here, before the stream starts.
    let (producer, consumer) = if capture {
        let (tx, rx) = rtrb::RingBuffer::new(config.sample_rate as usize * CAPTURE_SECONDS);
        (Some(tx), Some(rx))
    } else {
        (None, None)
    };
    let input = InputSide {
        channels,
        channel,
        channel_peaks: channel_peaks.clone(),
        frames: frames.clone(),
        samples: producer,
    };
    let stream = match format {
        SampleFormat::F32 => build_meter::<f32>(device, config, input),
        SampleFormat::F64 => build_meter::<f64>(device, config, input),
        SampleFormat::I16 => build_meter::<i16>(device, config, input),
        SampleFormat::I32 => build_meter::<i32>(device, config, input),
        SampleFormat::U16 => build_meter::<u16>(device, config, input),
        SampleFormat::U8 => build_meter::<u8>(device, config, input),
        SampleFormat::I8 => build_meter::<i8>(device, config, input),
        other => {
            return Err(AudioError::Unsupported {
                device: device_name(device),
                detail: format!("{other}"),
            });
        }
    }
    .map_err(|e| map_error(device, e))?;
    stream.play().map_err(|e| map_error(device, e))?;
    Ok(LevelMeter {
        _stream: stream,
        channel_peaks,
        frames,
        samples: consumer,
        sample_rate: config.sample_rate,
        device_name: device_name(device),
        channels,
        channel,
        channel_missing,
    })
}

/// What the input callback owns: everything is allocated before the stream starts.
struct InputSide {
    channels: usize,
    channel: usize,
    channel_peaks: Arc<[AtomicU32; METERED_CHANNELS]>,
    frames: Arc<AtomicUsize>,
    samples: Option<rtrb::Producer<f32>>,
}

impl InputSide {
    /// Handles one block from the device: measures every channel and passes
    /// the microphone channel on. Runs on the audio thread, so it does not
    /// allocate, lock or block.
    fn process<T>(&mut self, data: &[T])
    where
        T: SizedSample,
        f32: FromSample<T>,
    {
        let mut peaks = [0.0_f32; METERED_CHANNELS];
        split_block(data, self.channels, self.channel, &mut peaks, |sample| {
            if let Some(samples) = &mut self.samples {
                // A full buffer drops samples; the program reads often.
                let _ = samples.push(sample);
            }
        });
        // For non-negative floats the bit patterns sort like the values,
        // so an integer maximum on the bits is a float maximum.
        for (stored, peak) in self.channel_peaks.iter().zip(peaks) {
            stored.fetch_max(peak.to_bits(), Ordering::Relaxed);
        }
        self.frames
            .fetch_add(data.len() / self.channels, Ordering::Relaxed);
    }
}

/// Splits an interleaved block: raises `peaks` to the loudest value of each
/// channel and hands the samples of `channel` to `keep`, one per frame.
fn split_block<T>(
    data: &[T],
    channels: usize,
    channel: usize,
    peaks: &mut [f32; METERED_CHANNELS],
    mut keep: impl FnMut(f32),
) where
    T: SizedSample,
    f32: FromSample<T>,
{
    for frame in data.chunks_exact(channels.max(1)) {
        for (peak, &sample) in peaks.iter_mut().zip(frame) {
            *peak = peak.max(f32::from_sample(sample).abs());
        }
        if let Some(&sample) = frame.get(channel) {
            keep(f32::from_sample(sample));
        }
    }
}

fn build_meter<T>(
    device: &cpal::Device,
    config: cpal::StreamConfig,
    mut input: InputSide,
) -> Result<cpal::Stream, cpal::Error>
where
    T: SizedSample,
    f32: FromSample<T>,
{
    device.build_input_stream(
        config,
        move |data: &[T], _info: &cpal::InputCallbackInfo| input.process(data),
        |_err| {},
        None,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn microphone_channel_is_taken_alone() {
        // Two inputs: the voice on the first, faint hiss on the second.
        let data = [0.5_f32, 0.01, -0.25, -0.02, 0.125, 0.0];
        let mut peaks = [0.0; METERED_CHANNELS];
        let mut kept = Vec::new();
        split_block(&data, 2, 0, &mut peaks, |s| kept.push(s));
        // Not mixed with the other input, so the voice keeps its level.
        assert_eq!(kept, vec![0.5, -0.25, 0.125]);
        assert_eq!(peaks[0], 0.5);
        assert_eq!(peaks[1], 0.02);
        assert_eq!(peaks[2], 0.0);
    }

    #[test]
    fn second_channel_and_integer_samples() {
        let data = [0_i16, 16384, 0, -32768];
        let mut peaks = [0.0; METERED_CHANNELS];
        let mut kept = Vec::new();
        split_block(&data, 2, 1, &mut peaks, |s| kept.push(s));
        assert_eq!(kept, vec![0.5, -1.0]);
        assert_eq!(peaks[0], 0.0);
        assert_eq!(peaks[1], 1.0);
    }

    #[test]
    fn mono_device_and_channels_beyond_the_meter() {
        let mut peaks = [0.0; METERED_CHANNELS];
        let mut kept = Vec::new();
        split_block(&[0.25_f32, -0.5], 1, 0, &mut peaks, |s| kept.push(s));
        assert_eq!(kept, vec![0.25, -0.5]);
        assert_eq!(peaks[0], 0.5);

        // Ten channels: the meter covers the first eight, the tenth can still be used.
        let mut frame = [0.0_f32; 10];
        frame[9] = 0.75;
        let mut peaks = [0.0; METERED_CHANNELS];
        let mut kept = Vec::new();
        split_block(&frame, 10, 9, &mut peaks, |s| kept.push(s));
        assert_eq!(kept, vec![0.75]);
        assert!(peaks.iter().all(|&p| p == 0.0));
    }
}
