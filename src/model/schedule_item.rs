use std::sync::Arc;

use crate::model::LyricType;

#[derive(Clone, Debug)]
pub enum SchItem {
    Song {
        title: String,
        lyrics: Vec<(LyricType, String)>,
    },
    Verse {
        verses: Vec<[usize; 3]>,
    },
    Img(String, Arc<[u8]>),
}

impl SchItem {
    pub fn short(&self) -> String {
        match self {
            SchItem::Song { title, .. } => title.clone(),
            SchItem::Verse { verses } => {
                format!("{:?}, {:?}, {:?}", verses[0], verses[1], verses[2])
            }
            SchItem::Img(url, _) => url.clone(),
        }
    }
}
