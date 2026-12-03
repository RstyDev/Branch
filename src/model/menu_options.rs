#[derive(Debug, Clone, Default, PartialEq)]
pub enum MenuOptions {
    #[default]
    None,
    DataBase,
    Schedule,
    Projection,
}
