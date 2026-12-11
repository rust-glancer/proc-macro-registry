use rust_xlsxwriter::{Format, XlsxSerialize as Spreadsheet};

const WIDTH: f64 = 20.0;

fn header_style() -> Format {
    Format::new().set_bold()
}

fn money_style() -> Format {
    Format::new().set_num_format("0.00")
}

#[derive(Spreadsheet)]
#[xlsx(header_format = header_style(), table_default)]
pub struct Item {
    #[xlsx(value_format = money_style(), column_width = WIDTH, rename = "Price")]
    pub amount: f64,
    #[serde(skip_serializing)]
    #[xlsx(value_format = omitted_style())]
    pub debug: bool,
}

#[test]
fn caller_can_construct_spreadsheet_options() {
    use rust_xlsxwriter::XlsxSerialize;

    let _: rust_xlsxwriter::SerializeFieldOptions = Item::to_serialize_field_options();
}
