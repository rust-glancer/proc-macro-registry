#[derive(Debug, harmos::Message)]
#[harmos(package = "fixture.api", name = "Report")]
pub struct WireReport {
    #[harmos(tag = 3)]
    pub count: u32,
}

#[derive(harmos_domain::Message)]
#[harmos_path(harmos_domain)]
pub struct Reply {
    pub value: u64,
}

#[derive(harmos_domain::Message, harmos_operations::Request)]
#[harmos_path(harmos_operations)]
#[request(response = Reply, output = Reply)]
pub struct Query {
    pub id: u32,
}

#[derive(harmos_domain::Described)]
#[harmos_path(harmos_domain)]
pub struct Description {
    #[serde(rename = "wire-name")]
    pub name: String,
}

#[derive(harmos_domain::Row)]
#[harmos_path(harmos_domain)]
pub struct Row {
    #[row(label = "Count")]
    pub count: u64,
}

pub fn types() -> harmos::encoding::FileDescriptorSet {
    <WireReport as harmos::Message>::types()
}

pub fn response(output: <Query as harmos_operations::RequestShape>::Response) -> u64 {
    output.value
}

pub fn row_metadata() -> &'static str {
    <Row as harmos_domain::RowMetadata>::ROW_METADATA_JSON
}
