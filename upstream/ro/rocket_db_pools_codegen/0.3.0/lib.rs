use core::convert::Infallible;
use rocket::figment::Figment;
use rocket_db_pools::{Database, Pool};

pub struct LocalPool;

#[rocket::async_trait]
impl Pool for LocalPool {
    type Connection = ();
    type Error = Infallible;

    async fn init(_: &Figment) -> Result<Self, Self::Error> {
        Ok(Self)
    }

    async fn get(&self) -> Result<Self::Connection, Self::Error> {
        Ok(())
    }

    async fn close(&self) {}
}

#[derive(Database)]
#[database("test_db")]
pub struct Db(LocalPool);

#[derive(rocket_db_pools_codegen::Database)]
#[database("secondary_db")]
pub struct SecondaryDb(LocalPool);

pub fn mount() -> rocket::Rocket<rocket::Build> {
    rocket::build().attach(Db::init())
}
