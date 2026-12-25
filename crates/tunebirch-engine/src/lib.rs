//! The state machine, the queue, the action list and the backend that runs them: the top of the
//! audio stack, naming neither cpal nor the network. A station arrives already opened.

pub mod player {
    pub mod engine;
}
