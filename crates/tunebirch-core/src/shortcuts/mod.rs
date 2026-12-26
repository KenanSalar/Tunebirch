//! What the keyboard runs: the actions, the keys each has, and which action a press comes to. Plain
//! types with no clock and no window, so whoever hears the keys says when a wait is up and carries
//! an action out.

pub mod action;
pub mod keymap;
pub mod press;
pub mod recorder;
pub mod resolver;
pub mod sequence;
