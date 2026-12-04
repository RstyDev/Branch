use std::sync::Arc;

use chrono::NaiveTime;

use crate::model::LyricType;

#[derive(Clone, Debug)]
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

// impl SchItem {
//     pub fn short(&self) -> String {
//         match self {
//             SchItem::Song { title, .. } => title.clone(),
//             SchItem::Verse { verses } => {
//                 let verses = verses
//                     .into_iter()
//                     .map(|s| s.indexes.to_owned())
//                     .collect::<Vec<_>>();
//                 format!("{:?}, {:?}, {:?}", verses[0], verses[1], verses[2])
//             }
//             SchItem::Img(url, _) => url.clone(),
//             SchItem::Timer { time, .. } => time.to_string(),
//         }
//     }
// }

#[derive(Clone, Debug)]
pub struct BibleVerse {
    pub indexes: [usize; 3],
    pub bold: bool,
}
