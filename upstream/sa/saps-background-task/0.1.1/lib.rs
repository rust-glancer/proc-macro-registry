extern crate self as saps;

pub use serde_json::Value;
pub extern crate sqlx;

pub mod errors {
    pub mod saps {
        pub type SapsError = ();
    }
}

pub mod dal {
    pub mod connections {
        use crate::{
            background_tasks::dal::{model::QueuedTask, tx_definitions::InsertBackgroundTask},
            errors::saps::SapsError,
        };

        pub trait YieldPostGresPool {}

        pub struct BackgroundTaskPostGresDescriptor<T>(std::marker::PhantomData<T>);

        impl<T: YieldPostGresPool> InsertBackgroundTask for BackgroundTaskPostGresDescriptor<T> {
            async fn insert_background_task(_task: QueuedTask) -> Result<bool, SapsError> {
                Ok(false)
            }
        }
    }
}

pub mod background_tasks {
    pub mod dal {
        pub mod model {
            pub struct QueuedTask;

            impl QueuedTask {
                pub fn new(_: &str, _: serde_json::Value) -> Self {
                    Self
                }
            }
        }

        pub mod tx_definitions {
            pub trait InsertBackgroundTask {
                async fn insert_background_task(
                    task: super::model::QueuedTask,
                ) -> Result<bool, crate::errors::saps::SapsError>;
            }
        }
    }

    pub mod registry {
        use std::{
            collections::HashMap,
            future::Future,
            pin::Pin,
            sync::{LazyLock, RwLock},
        };

        type Work = fn(
            serde_json::Value,
            &'static sqlx::PgPool,
        ) -> Pin<
            Box<dyn Future<Output = Result<(), crate::errors::saps::SapsError>> + Send>,
        >;

        pub static TASK_REGISTRY: LazyLock<RwLock<HashMap<String, Work>>> =
            LazyLock::new(|| RwLock::new(HashMap::new()));
    }
}

#[saps_background_task::background_task]
async fn index(count: usize) {
    let _seen = count + 1;
}
