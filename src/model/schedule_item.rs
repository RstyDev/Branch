use crate::model::LyricType;
use std::path::PathBuf;

#[derive(Clone, Debug)]
pub enum SchItem {
    Song {
        title: String,
        lyrics: Vec<(LyricType, String)>,
    },
    Verse {
        verses: Vec<String>,
    },
    Img(PathBuf),
}


