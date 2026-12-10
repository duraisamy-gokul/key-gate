use sqlx::AnyPool;

pub(crate) struct Db {
    pub(crate) pool: AnyPool,
}
