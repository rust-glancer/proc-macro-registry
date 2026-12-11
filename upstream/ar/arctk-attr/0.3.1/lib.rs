use std::path::Path;

use arctk::fs::{File, Save};
pub use arctk::{err, fs};

#[arctk_attr::file]
pub struct Record {
    pub count: u32,
}

#[arctk_attr::input]
pub struct Input {
    pub count: u32,
}

#[arctk_attr::save]
pub struct Snapshot {
    pub count: u32,
}

pub fn exercise(path: &Path) -> Result<u32, arctk::err::Error> {
    Snapshot { count: 5 }.save_data(path)?;
    let record = Record::load(path)?;
    let input = Input::load(path)?;
    Ok(record.count + input.count)
}

mod output {
    // Output implements save directly. ARCTK 1.0.15 requires save_data on
    // its Save trait, so this fixture exposes the contract Output expects.
    mod arctk {
        pub use ::arctk::err;

        pub mod fs {
            pub use ::arctk::fs::as_json;

            pub trait Save {
                fn save(&self, path: &std::path::Path) -> Result<(), ::arctk::err::Error>;
            }
        }
    }

    use arctk::fs::Save;

    #[arctk_attr::output]
    pub struct Report {
        pub count: u32,
    }

    pub fn exercise(path: &std::path::Path) -> Result<(), ::arctk::err::Error> {
        Report { count: 7 }.save(path)
    }
}

pub use output::exercise as write_report;
