//! Melodílna core: pure logic without system dependencies.
//!
//! Music theory helpers, ChordPro, chord progressions, synthesis and the
//! sequencer (rendering into `f32` buffers), the data folder model and the
//! writing games all live here so they can be tested without a terminal or
//! an audio device.

pub mod audio;
pub mod chordpro;
pub mod echo;
pub mod editor_text;
pub mod folder;
pub mod games;
pub mod glossary;
pub mod guide;
pub mod ideas;
pub mod lang;
pub mod library;
pub mod music;
pub mod progressions;
pub mod session;
pub mod settings;
pub mod song;
pub mod text;
pub mod voice;
