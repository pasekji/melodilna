//! Everything audible. All of it renders into plain `f32` buffers so it can be
//! written to WAV files and tested without an audio device.

pub mod analysis;
pub mod effects;
pub mod engine;
pub mod level;
pub mod live;
pub mod pitch;
pub mod sequencer;
pub mod soundfont;
pub mod synth;
pub mod tone;
pub mod wav;
