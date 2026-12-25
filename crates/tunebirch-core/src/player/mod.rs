//! What the player publishes and the commands it takes back, as plain types: whatever only reports
//! on playback or steers it names these and not the engine.

pub mod events;
#[doc(hidden)]
pub mod fixtures;
pub mod levels;
pub mod now_playing;
pub mod status;
pub mod view_model;
