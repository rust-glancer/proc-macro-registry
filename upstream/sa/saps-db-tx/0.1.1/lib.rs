extern crate self as saps;

pub extern crate sqlx;

pub mod dal {
    pub mod connections {
        pub trait YieldPostGresPool: Sync {}
    }
}

pub struct Repository<T>(T);

pub trait Read {
    fn count(&self, limit: usize) -> impl std::future::Future<Output = sqlx::Result<usize>> + Send;
}

#[saps_db_tx::db_transaction(Repository, Read)]
async fn count(&self, limit: usize) -> usize {
    Ok(limit)
}
