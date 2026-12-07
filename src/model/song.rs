use std::collections::BTreeMap;

use sqlx::{Pool, QueryBuilder, Sqlite};

use crate::model::LyricType;

#[derive(Default, Debug, Clone)]
pub struct Song {
    id: Option<i64>,
    title: String,
    pub lyrics: BTreeMap<LyricType, String>,
    pub order: Vec<LyricType>,
}

impl Song {
    // pub fn new(title: String, lyrics: BTreeMap<LyricType, String>, order: Vec<LyricType>) -> Self {
    //     Self {
    //         id: None,
    //         title,
    //         lyrics,
    //         order,
    //     }
    // }
    pub fn title(&self) -> &str {
        &self.title
    }
    // pub fn lyrics(&self) -> &BTreeMap<LyricType, String> {
    //     &self.lyrics
    // }
    // pub fn lyrics_mut(&mut self) -> &BTreeMap<LyricType, String> {
    //     &self.lyrics
    // }
    // pub fn order(&self) -> &Vec<LyricType> {
    //     &self.order
    // }
    pub fn set_title(&mut self, title: impl Into<String>) {
        self.title = title.into();
    }
    pub fn add_lyrics(&mut self, lyric: LyricType, text: String) {
        self.lyrics.insert(lyric, text);
    }
    // pub async fn get(db: &Pool<Sqlite>) -> Result<Song, String> {

    // }

    // pub async fn get(pool: Pool<Sqlite>, song_id: i64) -> Result<Option<Song>, sqlx::Error> {
    //     let rows = sqlx::query!(
    //         r#"
    //     SELECT
    //         s.id AS "song_id!",
    //         s.title AS "title!",
    //         sl.lyric_type AS "lyric_type?",
    //         sl.type_num AS "type_num?",
    //         sl.lyrics AS "lyrics?",
    //         so.position AS "position?"
    //     FROM songs s
    //     LEFT JOIN song_lyrics sl
    //         ON sl.song_id = s.id
    //     LEFT JOIN song_order so
    //         ON so.song_id = sl.song_id
    //         AND so.lyric_type = sl.lyric_type
    //         AND so.type_num = sl.type_num
    //     WHERE s.id = ?
    //     ORDER BY so.position
    //     "#,
    //         song_id
    //     )
    //     .fetch_all(&pool)
    //     .await?;

    //     let Some(first) = rows.first() else {
    //         return Ok(None);
    //     };

    //     let mut song = Song {
    //         id: Some(first.song_id),
    //         title: first.title.clone(),
    //         lyrics: BTreeMap::new(),
    //         order: Vec::new(),
    //     };

    //     for row in rows {
    //         let (Some(lyric_type), Some(type_num), Some(lyrics)) =
    //             (row.lyric_type, row.type_num, row.lyrics)
    //         else {
    //             continue;
    //         };

    //         let key = LyricType::from_desc(lyric_type, type_num as u8);

    //         song.lyrics.entry(key.clone()).or_insert(lyrics);

    //         if row.position.is_some() {
    //             song.order.push(key);
    //         }
    //     }

    //     Ok(Some(song))
    // }
    pub async fn get_all(pool: &Pool<Sqlite>) -> Result<Vec<Song>, sqlx::Error> {
    let rows = sqlx::query!(
        r#"
        SELECT
            s.id AS "song_id!",
            s.title AS "title!",
            sl.lyric_type AS "lyric_type?",
            sl.type_num AS "type_num?",
            sl.lyrics AS "lyrics?"
        FROM songs s
        LEFT JOIN song_lyrics sl
            ON sl.song_id = s.id
        ORDER BY s.id
        "#
    )
    .fetch_all(pool)
    .await?;

    let order_rows = sqlx::query!(
        r#"
        SELECT song_id, lyric_type, type_num
        FROM song_order
        ORDER BY song_id, position
        "#
    )
    .fetch_all(pool)
    .await?;

    let mut songs = BTreeMap::new();

    for row in rows {
        let song = songs.entry(row.song_id).or_insert_with(|| Song {
            id: Some(row.song_id),
            title: row.title,
            lyrics: BTreeMap::new(),
            order: Vec::new(),
        });

        let (Some(lyric_type), Some(type_num)) = (row.lyric_type, row.type_num) else {
            continue;
        };

        let key = LyricType::from_desc(lyric_type, type_num as u8);

        if let Some(lyrics) = row.lyrics {
            song.lyrics.insert(key, lyrics);
        }
    }

    for row in order_rows {
        if let Some(song) = songs.get_mut(&row.song_id) {
            let key = LyricType::from_desc(row.lyric_type, row.type_num as u8);
            song.order.push(key);
        }
    }

    let mut result: Vec<Song> = songs.into_values().collect();
    result.sort_by(|a, b| a.title.cmp(&b.title));

    Ok(result)
}
    pub async fn save(&mut self, db: &Pool<Sqlite>) -> Result<(), String> {
        let mut tx = db.begin().await.map_err(|e| e.to_string())?;
        let q = sqlx::query!("insert into songs (title) values (?)", self.title)
            .execute(db)
            .await
            .map_err(|e| e.to_string())?;
        let id = q.last_insert_rowid();
        self.id = Some(id);
        /*song_id INTEGER NOT NULL,
           lyric_type TEXT NOT NULL,
           type_num INTEGER NOT NULL,
           lyrics TEXT NOT NULL,
        */

        if !self.lyrics.is_empty() {
            let mut query = QueryBuilder::<Sqlite>::new(
                "INSERT INTO song_lyrics (song_id, lyric_type, type_num, lyrics) ",
            );

            query.push_values(&self.lyrics, |mut b, (lyric_type, lyrics)| {
                b.push_bind(id)
                    .push_bind(lyric_type.string())
                    .push_bind(lyric_type.num() as i64)
                    .push_bind(lyrics);
            });

            query
                .build()
                .execute(&mut *tx)
                .await
                .map_err(|e| e.to_string())?;
        }

        // 3. Insert entire order in one query

        if !self.order.is_empty() {
            let mut query = QueryBuilder::<Sqlite>::new(
                "INSERT INTO song_order (song_id, position, lyric_type, type_num) ",
            );

            query.push_values(
                self.order.iter().enumerate(),
                |mut b, (position, lyric_type)| {
                    b.push_bind(id)
                        .push_bind(position as i64)
                        .push_bind(lyric_type.string())
                        .push_bind(lyric_type.num() as i64);
                },
            );

            query
                .build()
                .execute(&mut *tx)
                .await
                .map_err(|e| e.to_string())?;
        }

        tx.commit().await.map_err(|e| e.to_string())?;

        Ok(())
    }
    pub async fn update(&self, db: &Pool<Sqlite>) -> Result<(), String> {
        let id = self.id.ok_or("Song has no ID")?;
        let mut tx = db.begin().await.map_err(|e| e.to_string())?;
        // 1. Update song title
        sqlx::query!("UPDATE songs SET title = ? WHERE id = ?", self.title, id)
            .execute(&mut *tx)
            .await
            .map_err(|e| e.to_string())?;

        // 2. Delete existing lyrics and order
        sqlx::query!("DELETE FROM song_lyrics WHERE song_id = ?", id)
            .execute(&mut *tx)
            .await
            .map_err(|e| e.to_string())?;

        sqlx::query!("DELETE FROM song_order WHERE song_id = ?", id)
            .execute(&mut *tx)
            .await
            .map_err(|e| e.to_string())?;

        // 3. Insert updated lyrics
        if !self.lyrics.is_empty() {
            let mut query = QueryBuilder::<Sqlite>::new(
                "INSERT INTO song_lyrics (song_id, lyric_type, type_num, lyrics) ",
            );

            query.push_values(&self.lyrics, |mut b, (lyric_type, lyrics)| {
                b.push_bind(id)
                    .push_bind(lyric_type.string())
                    .push_bind(lyric_type.num() as i64)
                    .push_bind(lyrics);
            });

            query
                .build()
                .execute(&mut *tx)
                .await
                .map_err(|e| e.to_string())?;
        }

        // 4. Insert updated order
        if !self.order.is_empty() {
            let mut query = QueryBuilder::<Sqlite>::new(
                "INSERT INTO song_order (song_id, position, lyric_type, type_num) ",
            );

            query.push_values(
                self.order.iter().enumerate(),
                |mut b, (position, lyric_type)| {
                    b.push_bind(id)
                        .push_bind(position as i64)
                        .push_bind(lyric_type.string())
                        .push_bind(lyric_type.num() as i64);
                },
            );

            query
                .build()
                .execute(&mut *tx)
                .await
                .map_err(|e| e.to_string())?;
        }

        tx.commit().await.map_err(|e| e.to_string())?;

        Ok(())
    }
    pub async fn delete(&mut self, db: &Pool<Sqlite>) -> Result<(), String> {
        let id = self.id.ok_or("Song has no ID")?;

        let mut tx = db.begin().await.map_err(|e| e.to_string())?;

        // 1. Delete lyrics
        sqlx::query!("DELETE FROM song_lyrics WHERE song_id = ?", id)
            .execute(&mut *tx)
            .await
            .map_err(|e| e.to_string())?;

        // 2. Delete order
        sqlx::query!("DELETE FROM song_order WHERE song_id = ?", id)
            .execute(&mut *tx)
            .await
            .map_err(|e| e.to_string())?;

        // 3. Delete song
        let result = sqlx::query!("DELETE FROM songs WHERE id = ?", id)
            .execute(&mut *tx)
            .await
            .map_err(|e| e.to_string())?;

        if result.rows_affected() == 0 {
            return Err("Song not found".to_string());
        }

        tx.commit().await.map_err(|e| e.to_string())?;

        self.id = None;

        Ok(())
    }

}
