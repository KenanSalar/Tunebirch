-- What the user pinned to the Home page, oldest first by id. AUTOINCREMENT keeps the id of a deleted
-- pin from being handed out again, so an undo finds a deleted playlist's place still free.
CREATE TABLE home_pins (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    album_id INTEGER UNIQUE REFERENCES albums (id) ON DELETE CASCADE,
    artist_id INTEGER UNIQUE REFERENCES artists (id) ON DELETE CASCADE,
    playlist_id INTEGER UNIQUE REFERENCES playlists (id) ON DELETE CASCADE,
    CHECK (
        (album_id IS NOT NULL) + (artist_id IS NOT NULL) + (playlist_id IS NOT NULL) = 1
    )
);

-- A rename in the tags files the songs under a new album or artist and prunes the emptied one, whose
-- pin would go with it. So a pin moves along with the last song to leave. Where the new row has a
-- pin already, the old one stays behind for the prune to take.
CREATE TRIGGER home_pins_follow_album AFTER
UPDATE OF album_id ON tracks WHEN old.album_id <> new.album_id BEGIN
UPDATE home_pins
SET
    album_id = new.album_id
WHERE
    album_id = old.album_id
    AND NOT EXISTS (SELECT 1 FROM tracks WHERE album_id = old.album_id)
    AND NOT EXISTS (SELECT 1 FROM home_pins WHERE album_id = new.album_id);

END;

-- An artist still credited on another song is no rename. This song's own credits are skipped, being
-- rewritten only after its row. Artist 1 is Unknown Artist, so a song losing its artist tag, or an
-- untagged one gaining it, renames nobody.
CREATE TRIGGER home_pins_follow_artist AFTER
UPDATE OF artist_id ON tracks WHEN old.artist_id <> new.artist_id
AND old.artist_id <> 1
AND new.artist_id <> 1 BEGIN
UPDATE home_pins
SET
    artist_id = new.artist_id
WHERE
    artist_id = old.artist_id
    AND NOT EXISTS (
        SELECT 1 FROM track_artists WHERE artist_id = old.artist_id AND track_id <> new.id
    )
    AND NOT EXISTS (SELECT 1 FROM home_pins WHERE artist_id = new.artist_id);

END;
