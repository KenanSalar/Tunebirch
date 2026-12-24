use tunebirch_core::error::AppError;

use super::*;

fn json_err(e: serde_json::Error) -> AppError {
    AppError::validation("json error", e)
}

#[test]
fn persistable_queue_serde_roundtrip() -> Result<(), AppError> {
    let queue = PersistableQueue { track_ids: vec![10, 20, 30], current_index: 1 };
    let json = serde_json::to_string(&queue).map_err(json_err)?;
    let deserialized: PersistableQueue = serde_json::from_str(&json).map_err(json_err)?;
    assert_eq!(queue, deserialized);
    Ok(())
}

#[test]
fn persistable_queue_empty() -> Result<(), AppError> {
    let queue = PersistableQueue { track_ids: vec![], current_index: -1 };
    let json = serde_json::to_string(&queue).map_err(json_err)?;
    let deserialized: PersistableQueue = serde_json::from_str(&json).map_err(json_err)?;
    assert_eq!(queue, deserialized);
    Ok(())
}

#[test]
fn persisted_playback_serde_roundtrip_with_and_without_a_station() -> Result<(), AppError> {
    for station_id in [Some(42_i64), None] {
        let persisted = PersistedPlayback {
            queue: PersistableQueue { track_ids: vec![1, 2, 3], current_index: 1 },
            station_id,
        };

        let json = serde_json::to_string(&persisted).map_err(json_err)?;
        let back: PersistedPlayback = serde_json::from_str(&json).map_err(json_err)?;

        assert_eq!(back, persisted);
    }
    Ok(())
}

/// The flatten is what keeps an already-shipped `queue.json` readable: a file written before the
/// station rode along carries the queue's two fields at the top level and no `station_id` at all.
/// Nesting the queue, or dropping the `default`, turns every such install into a lost queue on the
/// first launch after an update.
#[test]
fn a_queue_file_written_before_stations_still_parses() -> Result<(), AppError> {
    let shipped = r#"{"track_ids":[7,8],"current_index":1}"#;

    let back: PersistedPlayback = serde_json::from_str(shipped).map_err(json_err)?;

    assert_eq!(back.queue.track_ids, vec![7, 8]);
    assert_eq!(back.queue.current_index, 1);
    assert_eq!(back.station_id, None, "an old file tunes no station");
    Ok(())
}
