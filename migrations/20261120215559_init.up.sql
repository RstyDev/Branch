DROP TABLE IF EXISTS songs;
CREATE TABLE songs (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    title TEXT NOT NULL
);

-- Equivale al BTreeMap<LyricType, String>
DROP TABLE IF EXISTS song_lyrics;
CREATE TABLE song_lyrics (
    song_id INTEGER NOT NULL,
    lyric_type TEXT NOT NULL,
    type_num INTEGER NOT NULL,
    lyrics TEXT NOT NULL,

    PRIMARY KEY (lyric_type, type_num, song_id),
    FOREIGN KEY (song_id)
        REFERENCES songs(id)
        ON DELETE CASCADE
);
DROP TABLE IF EXISTS song_order;
-- Equivale al Vec<LyricType>
CREATE TABLE song_order (
    song_id INTEGER NOT NULL,
    position INTEGER NOT NULL,
    lyric_type TEXT NOT NULL,
    type_num INTEGER NOT NULL,

    PRIMARY KEY (song_id, position),

    FOREIGN KEY (song_id)
        REFERENCES songs(id)
        ON DELETE CASCADE,

    FOREIGN KEY (lyric_type, type_num, song_id)
        REFERENCES song_lyrics(lyric_type, type_num, song_id)
        ON DELETE CASCADE
);