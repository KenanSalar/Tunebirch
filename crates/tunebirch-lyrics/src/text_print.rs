//! Whether a sheet's text changed, byte for byte.

/// What a sheet's text hashes to, held in place of a second copy of the text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TextPrint([u8; 16]);

impl TextPrint {
    #[must_use]
    pub fn of(text: &str) -> Self {
        let mut print = [0; 16];
        blake3::Hasher::new().update(text.as_bytes()).finalize_xof().fill(&mut print);
        Self(print)
    }
}
