//! The HTTP primitives every fetch shares, in `services::net`, the radio, lyrics and `AutoEq`
//! clients built on them, and the artwork and logo fetchers.

pub mod services {
    pub mod net;
}

pub mod media {
    pub mod fetch;
}
