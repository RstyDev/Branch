use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::{db::AsyncState, model::{SchItem, SchItemJson}, windows::SongsSection};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Schedule {
    items: Vec<SchItem>,
    selected: Option<usize>,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ScheduleJson {
    items: Vec<SchItemJson>,
    selected: Option<usize>,
}

impl Schedule {
    pub fn new(items: Vec<SchItem>) -> Self {
        Self {
            items,
            selected: None,
        }
    }
    pub fn items(&self) -> &Vec<SchItem> {
        &self.items
    }
    pub fn items_mut(&mut self) -> &mut Vec<SchItem> {
        &mut self.items
    }
    // pub fn set_items(&mut self, items: Vec<SchItem>) {
    //     self.items = items;
    // }
    pub fn selected(&self) -> Option<usize> {
        self.selected
    }
    pub fn select(&mut self, selected: Option<usize>) {
        self.selected = selected;
    }
    pub fn to_json(&self) -> ScheduleJson {
        ScheduleJson { items: self.items.iter().filter_map(|i|i.to_json()).collect(), selected: self.selected }
    }
    pub fn from_json(json: &ScheduleJson, images: &Vec<(String, Arc<[u8]>)>, songs: &SongsSection) -> Schedule {
        match songs.state() {
            AsyncState::Ready(songs) => {
                Schedule { items: json.items.iter().map(|item|{
                    SchItem::from_json(item, images, songs)
                }).collect(), selected: json.selected }
            },
            _=> Schedule::default()
        }
    }
}
