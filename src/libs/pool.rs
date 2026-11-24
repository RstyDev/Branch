use std::rc::Rc;

use sqlx::Sqlite;
use tokio::runtime::Runtime;

#[derive(Debug, Clone)]
pub struct Pool {
    pub rt: Rc<Runtime>,
    pub db: sqlx::Pool<Sqlite>,
}
