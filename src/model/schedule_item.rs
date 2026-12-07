use std::sync::Arc;

use chrono::NaiveTime;
use serde::{Deserialize, Serialize};

use crate::{model::{LyricType, Song}, windows::SongsSection};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum SchItem {
    Song {
        title: String,
        lyrics: Vec<(LyricType, String)>,
    },
    Verse {
        verses: Vec<BibleVerse>,
    },
    Img(String, Arc<[u8]>),
    Timer {
        time: NaiveTime,
        previous_text: String,
        next_text: String,
    },
}

impl SchItem {
    pub fn to_json(&self) -> Option<SchItemJson> {
        match self {
            SchItem::Song { title, .. } => Some(SchItemJson::Song(title.to_owned())),
            SchItem::Verse { verses } => Some(SchItemJson::Verse { verses: verses.to_owned() }),
            SchItem::Img(dir, ..) => Some(SchItemJson::Img(dir.to_owned())),
            SchItem::Timer { time, previous_text, next_text } => Some(SchItemJson::Timer { time: time.to_owned(), previous_text: previous_text.to_owned(), next_text: next_text.to_owned() }),
        }
    }
    pub fn from_json(json: &SchItemJson, images: &Vec<(String, Arc<[u8]>)>, songs: &Result<Vec<Song>,sqlx::Error>) -> SchItem {
        match json.clone() {
            SchItemJson::Verse { verses } => SchItem::Verse { verses },
            SchItemJson::Timer { time, previous_text, next_text } => SchItem::Timer { time, previous_text, next_text },
            SchItemJson::Img(i) => SchItem::Img(i.to_owned(),images.into_iter().find_map(|img|if img.0.eq(&i) {Some(img.1.clone())} else {None}).unwrap_or(Arc::new([0]))),
            SchItemJson::Song(s) => SchItem::Song { title: s.to_owned(), lyrics: songs.as_ref().map(|songs|songs
                .iter()
                .find(|song|s.eq(song.title()))
                .map(|song|song.order
                    .iter()
                    .filter_map(|lyric|{
                        song.lyrics.get(lyric).map(|text|(lyric.clone(),text.clone()))
                    }).collect())).unwrap_or_default().unwrap_or_default()},
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum SchItemJson {
    Song (String),
    Verse {
        verses: Vec<BibleVerse>,
    },
    Img(String),
    Timer {
        time: NaiveTime,
        previous_text: String,
        next_text: String,
    },
}


#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BibleVerse {
    pub indexes: [usize; 3],
    pub bold: bool,
}
