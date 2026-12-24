//! The loudness targets a gain is reckoned against, one home for each so a measured gain and a
//! tagged one level to the same place, which of the two a track plays, and what measuring answers.

use rusqlite::types::{FromSql, FromSqlResult, ValueRef};

/// The integrated loudness `ReplayGain` 2.0 levels a track to, and so what every gain the library
/// stores is relative to.
pub const REPLAYGAIN_REFERENCE_LUFS: f64 = -18.0;

/// The integrated loudness an Opus `R128_*_GAIN` tag levels to, fixed by RFC 7845 §5.2.
pub const R128_REFERENCE_LUFS: f64 = -23.0;

/// A gain and the peak its clipping guard caps it by, as a gain tag and its peak tag state them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Gain {
    /// Against [`REPLAYGAIN_REFERENCE_LUFS`].
    pub db: f64,
    /// The loudest sample over every channel, linear with 1.0 at full scale. A sample peak, not a
    /// true peak: the guard caps a boost at `1 / peak` to keep the samples we produce under
    /// full scale, which a sample peak bounds exactly.
    pub peak: f64,
}

/// What a track's measurement leaves to record. [`Self::OutOfReach`] alone records nothing.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TrackOutcome {
    Measured(Gain),
    /// Nothing to level: silent, under one gating block, or a file that is there but would not
    /// open or read through, which would fail the same way next time.
    NoResult,
    /// The decode failed on a file that has gone, as on an unmounted drive, or that another program
    /// held locked, either of which may come back.
    OutOfReach,
}

/// Each member's outcome, and the album's gain metered over all of them as one whole.
#[derive(Debug, Clone, PartialEq)]
pub struct AlbumOutcome {
    /// One per member, in the order given.
    pub tracks: Vec<TrackOutcome>,
    /// Only where every member was read to its end and some block rose above the gate.
    pub album: Option<Gain>,
}

/// Where a track's gains came from: the file's own tags, or our own measurement of an untagged
/// file, which plays only while measuring is switched on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GainOrigin {
    #[default]
    Tagged,
    Measured,
}

/// Read from whether a measurement stood in for the tags.
impl FromSql for GainOrigin {
    fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
        let measured = bool::column_result(value)?;
        Ok(if measured { Self::Measured } else { Self::Tagged })
    }
}
