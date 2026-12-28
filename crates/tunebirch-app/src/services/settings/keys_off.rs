//! A set of switches kept as the keys of those turned off, so one added later starts on and a key no
//! build knows is ignored, yet stays in the file.

pub(super) fn is_on(off: &[String], key: &str) -> bool {
    !off.iter().any(|kept| kept == key)
}

pub(super) fn switch(off: &mut Vec<String>, key: &str, on: bool) {
    off.retain(|kept| kept != key);
    if !on {
        off.push(key.to_owned());
    }
}
