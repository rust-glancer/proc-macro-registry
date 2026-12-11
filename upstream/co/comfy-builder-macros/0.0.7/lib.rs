pub mod input {
    use comfy_builder_core::prelude::NodeInput;

    #[derive(NodeInput)]
    pub struct Parameters {
        pub score: i64,
    }
}

pub mod output {
    use comfy_builder_core::prelude::NodeOutput;

    #[derive(NodeOutput)]
    pub struct ResultField {
        pub score: i64,
    }
}

pub mod choice {
    use comfy_builder_core::prelude::Enum;

    #[derive(Enum)]
    pub enum Mode {
        #[display_name = "Manual"]
        Edit,
        Auto,
    }
}

pub mod extension {
    comfy_builder_core::prelude::boostrap!(api_version: "latest");
}
