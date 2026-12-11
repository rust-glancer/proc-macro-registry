use struct_convert::Convert;

#[derive(Convert)]
#[convert(from = "Source", into = "Target")]
pub struct Record {
    #[convert_field(rename = "data")]
    value: u32,
}

pub struct Source {
    pub data: u32,
}

pub struct Target {
    pub data: u32,
}

#[derive(Convert)]
#[convert(from_on = "Remote")]
pub struct Local {
    pub value: u32,
}

pub struct Remote {
    pub value: u32,
}

pub fn convert(source: Source, local: Local) -> (Target, Remote) {
    (Record::from(source).into(), Remote::from(local))
}
