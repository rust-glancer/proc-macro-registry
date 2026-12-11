use sdfg::Result;

pub mod pkg {
    pub mod bindings {
        pub struct Component;
    }

    pub mod functions {
        pub mod process_service {
            pub trait Guest {
                fn process(input_0: String) -> Result<String, String>;
            }
        }
    }
}

#[sdfg::sdf(fn_name = "process")]
pub fn process(value: String) -> Result<String> {
    Ok(value.to_uppercase())
}

pub fn component() -> Component {
    Component
}
