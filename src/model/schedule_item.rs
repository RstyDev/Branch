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
