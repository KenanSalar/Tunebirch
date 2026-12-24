use super::status::RepeatMode;
use super::view_model::PlayerViewModel;

/// Events that come *from* OS media controls (MPRIS, SMTC, `MediaPlayer`) into the player.
#[derive(Debug, Clone)]
pub enum PlayerEvent {
    Play,
    Pause,
    PlayPause,
    Next,
    Previous,
    Stop,
    SeekTo(u64),
    SetVolume(u32),
    SetShuffle(bool),
    SetRepeat(RepeatMode),
    SetSpeed(f64),
}

pub trait EventSink: Send + Sync + 'static {
    fn handle(&self, ev: PlayerEvent);
}

/// The OS media controls' push direction, synced by `with_state_emit` after every mutation.
pub trait MediaControlsSync: Send + Sync + 'static {
    fn sync(&self, vm: &PlayerViewModel);

    /// The playing position, on every poll. Cheap by contract: a backend that pays per push
    /// throttles itself, since only it knows what a push costs.
    fn update_position(&self, _position_ms: u64) {}

    /// The position jumped rather than advanced. MPRIS clients extrapolate between reads and
    /// learn of a jump only through this.
    fn seeked(&self, _position_ms: u64) {}
}
