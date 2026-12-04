use crate::model::SchItem;

#[derive(Clone, Debug, Default)]
pub struct Schedule {
    items: Vec<SchItem>,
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
}
