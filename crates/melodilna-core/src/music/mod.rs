//! Music logic in English notation: notes, chords, keys, guitar shapes as
//! tablature, transposition and capo, tempo words.

pub mod chord;
pub mod key;
pub mod note;
pub mod shapes;
pub mod tab;
pub mod tempo;
pub mod transpose;

pub use chord::{Chord, Quality};
pub use key::Key;
pub use note::{PitchClass, Spelling};
pub use shapes::{ChordShape, Difficulty};
