#[tixschema::model_schema(enable = ["jsonschema"])]
#[derive(serde::Serialize, serde::Deserialize)]
pub struct WorkerConfig {
    #[model_schema_prop(minimum = 1, maximum = 64)]
    pub workers: u32,
}

#[tixschema::service_schema_op(message = "refresh", one_way)]
pub async fn refresh() {}
