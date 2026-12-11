use delve::{
    EnumDisplay, EnumFields, EnumFromStr, EnumHasVariant, EnumModify, EnumToStr, EnumTuples,
    EnumVariantCount, EnumVariantNames,
};

#[derive(
    EnumVariantCount,
    EnumHasVariant,
    EnumVariantNames,
    EnumFields,
    EnumTuples,
    EnumFromStr,
    EnumToStr,
    EnumDisplay,
)]
pub enum Choice {
    #[delve(display = "ready")]
    Idle,
    #[delve(from = "first", from = "alternate", ascii_case_insensitive)]
    #[delve(to = "active", display = render)]
    Active(u32),
    Named {
        #[delve(rename_field = "actual")]
        value: u32,
        #[delve(skip)]
        cache: String,
    },
}

fn render(value: &u32) -> String {
    format!("active: {value}")
}

#[derive(EnumModify)]
pub enum Color {
    Rgb {
        #[delve(rename_field = "red")]
        r: u8,
    },
    Empty,
}

#[derive(EnumModify)]
pub enum TupleColor {
    Rgb(u8),
    Empty,
}
