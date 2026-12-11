#[derive(const_builder::ConstBuilder)]
pub struct Count {
    pub count: u32,
}

pub const COUNT: Count = Count::builder().count(2).build();

#[derive(const_builder::ConstBuilder)]
#[builder(rename = NewPort)]
pub struct Port {
    #[builder(default = 80, rename = on_port)]
    pub number: u16,
}

pub const PORT: Port = Port::builder().on_port(81).build();
