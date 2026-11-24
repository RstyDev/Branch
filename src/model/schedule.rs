use crate::model::SchItem;

#[derive(Clone, Debug, Default)]
pub struct Schedule {
    items: Vec<SchItem>,
}

impl Schedule {
    pub fn new(items: Vec<SchItem>) -> Self {
        Self {
            items,
            
        }
    }
    pub fn items(&self) -> &Vec<SchItem> {
        &self.items
    }
    pub fn items_mut(&mut self) -> &mut Vec<SchItem> {
        &mut self.items
    }
    pub fn set_items(&mut self, items: Vec<SchItem>) {
        self.items = items;
    }
}
